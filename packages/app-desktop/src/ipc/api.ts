import {
  deepAssign,
  find,
  recursiveKeys,
  serializeResult,
} from "@darkwrite/common";
import { ipcMain } from "electron";
import log from "electron-log";
import { ApiScope, ChannelPrefix, getChannelName } from "@/ipc/ipc-shared";
import {
  IPCHandler,
  type IPCMainListener,
  type IPCMainListenerWithoutEvent,
} from "@/types";

/** Recursive type for an API handler tree. Each leaf must be a handler. */
export type NestedApiBridge = {
  [key: string]: IPCHandler<boolean> | NestedApiBridge;
};

/**
 * Registers an IPC handler.
 * @param channel
 * @param withEvent whether the handler should receive the IPC event
 * @param listener
 * @param _ipcMain
 */
const registerHandler = (
  channel: string,
  withEvent: boolean,
  listener: IPCMainListener,
  _ipcMain = ipcMain,
) => {
  try {
    if (withEvent) {
      _ipcMain.handle(channel, async (event, ...args) => {
        return serializeResult(await listener(event, ...args));
      });
    } else {
      _ipcMain.handle(channel, async (_event, ...args) => {
        return serializeResult(
          await (listener as IPCMainListenerWithoutEvent)(...args),
        );
      });
    }
  } catch {
    log.error("Failed to register ", channel);
  }
};

const registerBridge = (channelPrefix: string, api: NestedApiBridge) => {
  recursiveKeys(api, (val) => val instanceof IPCHandler).forEach((keyPath) => {
    const handler = find(api, keyPath) as IPCHandler<boolean>;
    const channel = getChannelName(channelPrefix, keyPath);
    registerHandler(channel, handler.withEvent, handler.listener);
  });
};

/**
 * Builds the API skeleton for use by the preload script.
 * @param api
 * @returns
 */
export const buildPreloadObject = (api: NestedApiBridge) => {
  const obj = {};
  recursiveKeys(api, (val) => val instanceof IPCHandler).forEach((keyPath) =>
    deepAssign(obj, keyPath, true),
  );
  return obj;
};

const initialized: Record<ApiScope, boolean> = {
  [ApiScope.Workbench]: false,
  [ApiScope.WorkspaceManager]: false,
};

export function setupAPI(bridge: NestedApiBridge, permissionMode: ApiScope) {
  if (initialized[permissionMode]) return;
  ipcMain.handle(permissionMode, () => buildPreloadObject(bridge));
  registerBridge(ChannelPrefix[permissionMode], bridge);
  initialized[permissionMode] = true;
}
