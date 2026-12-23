import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type {
  DarkwriteUserSettings,
  NativeContextMenuData,
} from "@darkwrite/common";
import {
  type BrowserWindow,
  type BrowserWindowConstructorOptions,
  shell,
} from "electron";
import Config from "./config";
import { type ApiScope, withApiScopeArg } from "./ipc/ipc-shared";
import { isDev } from "./lib/dev";
import metadata from "./metadata.json";
import { WindowEvent } from "./types/window-events";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

function getTitlebarStyle(shouldUseSystemWindowFrame: boolean) {
  if (shouldUseSystemWindowFrame) {
    return "default";
  } else {
    if (process.platform === "darwin") return "hiddenInset";
    return "hidden";
  }
}

/** @deprecated */
export function constructWindow(
  prefs: DarkwriteUserSettings,
  backgroundColor: string = "#000",
): BrowserWindowConstructorOptions {
  const titleBarStyle = getTitlebarStyle(prefs.appearance.useSystemWindowFrame);
  return {
    webPreferences: {
      preload: join(__dirname, metadata.preloadScriptPath),
      devTools: true,
    },
    icon: isDev() ? join(__dirname, metadata.icons.development) : undefined,
    titleBarStyle,
    trafficLightPosition: {
      x: 15,
      y: 15,
    },
    ...(process.platform !== "darwin"
      ? {
          titleBarOverlay:
            titleBarStyle === "hidden"
              ? metadata.windowDefaults.titleBarOverlay
              : undefined,
        }
      : {}),
    autoHideMenuBar: true,
    // TODO: Persist window size
    width: metadata.windowDefaults.width,
    height: metadata.windowDefaults.height,
    backgroundColor,
  };
}

type WindowOptions = {
  useSystemWindowFrame?: boolean;
  width?: number;
  height?: number;
  backgroundColor?: string;
  apiScope: ApiScope;
};

/**
 * @returns the window options that are common to all application windows.
 */
export const getDefaultWindowOptions = ({
  useSystemWindowFrame = true,
  width = Config.Defaults.Window.Width,
  height = Config.Defaults.Window.Height,
  backgroundColor = Config.Defaults.Window.BackgroundColor,
  apiScope,
}: WindowOptions): BrowserWindowConstructorOptions => {
  const opts: BrowserWindowConstructorOptions = {
    icon: isDev() ? join(__dirname, Config.Defaults.Window.Icon) : undefined,
    width,
    height,
    backgroundColor,
    trafficLightPosition: Config.Defaults.Window.TrafficLightPosition,
    autoHideMenuBar: true,
    webPreferences: {
      preload: join(__dirname, Config.Runtime.PreloadScript),
      additionalArguments: [withApiScopeArg(apiScope)],
    },
  };

  const titlebarStyle = getTitlebarStyle(useSystemWindowFrame);
  opts.titleBarStyle = titlebarStyle;
  // we don't use the overlay on macOS
  if (process.platform !== "darwin" && titlebarStyle === "hidden") {
    opts.titleBarOverlay = {
      color: Config.Defaults.Window.TitlebarColor,
      symbolColor: Config.Defaults.Window.TitlebarSymbolColor,
      height: Config.Defaults.Window.TitlebarHeight,
    };
  }

  return opts;
};

export function setupWindowEvents(window: Electron.BrowserWindow) {
  window.on("enter-full-screen", () => {
    window.webContents.send(WindowEvent.ENTER_FULLSCREEN);
  });

  window.on("leave-full-screen", () => {
    window.webContents.send(WindowEvent.EXIT_FULLSCREEN);
  });

  window.webContents.on("context-menu", (_event, params) => {
    const data: NativeContextMenuData = {
      editable: params.isEditable,
      editActions: {
        cut: params.editFlags.canCut,
        copy: params.editFlags.canCopy,
        paste: params.editFlags.canPaste,
        pasteWithoutFormatting: params.editFlags.canPaste,
        selectAll: params.editFlags.canSelectAll,
        delete: params.editFlags.canDelete,
      },
      x: params.x,
      y: params.y,
      spellingSuggestions: params.dictionarySuggestions,
    };

    window.webContents.send(WindowEvent.CONTEXT_MENU, data);
  });
}

/**
 * Prevents URLs from loading inside the webview and routes them
 * to the default browser/app instead.
 * @param window
 */
export const denyExternalUrls = (window: BrowserWindow) => {
  window.webContents.setWindowOpenHandler(({ url }) => {
    shell.openExternal(url);
    return { action: "deny" };
  });
};

/**
 * Loads the correct application URL into the window.
 * @param window
 */
export const loadApplication = (win: BrowserWindow) => {
  if (isDev()) {
    win.loadURL(Config.Development.DevServerUrl);
  } else {
    win.loadFile(join(__dirname, Config.Runtime.WebcontentsHtml));
  }
};
