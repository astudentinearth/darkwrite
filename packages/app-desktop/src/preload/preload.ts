import {
  deepAssign,
  type FileLinkMetadata,
  type NativeContextMenuData,
  panic,
  recursiveKeys,
  type SerializedResult,
  type WindowEvents,
} from "@darkwrite/common";
import { Mutex } from "async-mutex";
import { contextBridge, ipcRenderer, webUtils } from "electron";
import {
  ApiScope,
  ChannelPrefix,
  extractApiScopeArg,
  getChannelName,
} from "@/types/ipc-shared";
import { AppMenuEvent, WindowEvent } from "@/types/window-events";

/**
 * Wraps around ipcRenderer.invoke() to type APIs
 * @template T Expected return type of invocation. This method's return type will be a Promise of that type.
 * @param channel IPC channel which will be handled
 * @param args Every other parameter which will be passed into ipcRenderer.invoke()
 * @returns
 */
const invoke = <T = void, E = unknown>(
  channel: string,
  ...args: unknown[]
): Promise<SerializedResult<T, E>> =>
  <Promise<SerializedResult<T, E>>>ipcRenderer.invoke(channel, ...args);

/**
 * Requests a list of API handlers from the main process, then builds a wrapper object around them.
 * @returns the API object with invoke calls. You need to expose it yourself.
 */
export const getApiObject = async (scope: ApiScope) => {
  // get a nested object in which all handler functions are equal to `true`
  const apiObject = await ipcRenderer.invoke(scope);
  // get the list of IPC channels, which are derived from the object's keys
  const handlerKeys = recursiveKeys(apiObject, (val) => val === true);
  const obj = {};
  for (const keyPath of handlerKeys) {
    const channel = getChannelName(ChannelPrefix[scope], keyPath);
    const handlerFunc = (...args: unknown[]) => {
      return invoke<unknown>(channel, ...args);
    };
    // replace each `true` with a wrapper to ipcRenderer.invoke
    deepAssign(obj, keyPath, handlerFunc);
  }
  return obj;
};

contextBridge.exposeInMainWorld("webUtils", webUtils);
contextBridge.exposeInMainWorld("isElectron", true);

const events: WindowEvents = {
  onEnterFullScreen: (callback: () => void) =>
    ipcRenderer.on(WindowEvent.ENTER_FULLSCREEN, () => callback()),
  onExitFullScreen: (callback: () => void) =>
    ipcRenderer.on(WindowEvent.EXIT_FULLSCREEN, () => callback()),
  onContextMenu: (callback: (data: NativeContextMenuData) => void) =>
    ipcRenderer.on(WindowEvent.CONTEXT_MENU, (_, data) => callback(data)),
  onFileLinkCreated: (callback: (link: FileLinkMetadata) => void) =>
    ipcRenderer.on(WindowEvent.FILE_LINK_CREATED, (_, link) => callback(link)),
  menu: {
    onCreateNote: (callback: () => void) =>
      ipcRenderer.on(AppMenuEvent.CREATE_NEW_NOTE, () => callback()),
  },
};

contextBridge.exposeInMainWorld("events", events);

let initialized = false;

// let's cover ourselves
const mutex = new Mutex();

const apiScope = extractApiScopeArg(process.argv);

if (!apiScope) {
  panic(`Invalid API scope passed to webcontents: ${apiScope}`);
}

// IMPORTANT: This must match the declaration under `window` in `global.d.ts`
// Verify both sides if changed, or it will fail at runtime.
const apiKey: Record<ApiScope, string> = {
  [ApiScope.Workbench]: "api",
  [ApiScope.WorkspaceManager]: "workspaceManagerApi",
};

const initalizeAPI = async () => {
  await mutex.runExclusive(async () => {
    if (initialized) return;
    contextBridge.exposeInMainWorld(
      apiKey[apiScope],
      await getApiObject(apiScope),
    );
    initialized = true;
  });
};

contextBridge.exposeInMainWorld("initPreload", initalizeAPI);
