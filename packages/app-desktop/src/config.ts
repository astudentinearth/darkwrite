import { tmpdir } from "node:os";
import { join } from "node:path";
import { app } from "electron";
import { isDev } from "./lib/dev";

const Links = {
  Website: "https://darkwrite.app",
  Documentation: "https://darkwrite.app/docs",
  Issues: "https://github.com/astudentinearth/darkwrite/issues",
};

const WORKSPACE_DIR = ".darkwrite/";

const Workspace = {
  /** The workspace format revision used by this version of Darkwrite. */
  CurrentRevision: 1,
  /** The subdirectory name to store Darkwrite data within workspace directories. */
  DataDirectory: WORKSPACE_DIR,
  /** Path to the workspace manifest file from the workspace root */
  ManifestPath: join(WORKSPACE_DIR, "workspace.toml"),
  /** The file extension order to check for a workspace wallpaper or icon `(.darkwrite/wallpaper.{ext})` */
  ImageExtensionPriority: ["png", "jpg", "jpeg", "webp", "gif"],
  /** Path to workspace SQLite database. */
  DatabasePath: join(WORKSPACE_DIR, "darkwrite.sqlite"),
};

const DATA_ROOT = process.env.DARKWRITE_ROOT_OVERRIDE
  ? process.env.DARKWRITE_ROOT_OVERRIDE
  : process.env.NODE_ENV === "test"
    ? join(tmpdir(), `darkwrite-${new Date().toISOString()}/`)
    : // `.config/Darkwrite` on Linux, `~Library/Application Support/Darkwrite` on macOS
      // `%APPDATA%/Darkwrite` on Windows
      join(app.getPath("userData"));

const APP_DATA_DIR = join(DATA_ROOT, "dwconfig/");

const AppData = {
  /** Path to store global user configuration under `RootDir` */
  ConfigDir: APP_DATA_DIR,
  /** Path to the root directory to store internal application data.
   * This can be overriden with the `DARKWRITE_ROOT_OVERRIDE` environment variable.
   * This will resolve to a temporary directory if `NODE_ENV` is set to `"test"`.
   */
  RootDir: DATA_ROOT,
  /** Path to global settings file. */
  SettingsFile: join(APP_DATA_DIR, "settings.toml"),
  /** Path to the global theme directory. */
  ThemeDir: join(APP_DATA_DIR, "themes/"),
  /** Path to file that stores known workspaces. */
  WorkspacesFile: join(APP_DATA_DIR, "workspaces.toml"),
  /** Backup file for workspace.toml for cases where it gets corrupted. */
  WorkspacesBackupFile: join(APP_DATA_DIR, "workspaces.toml.bak"),
  /**
   * Chromium dumpster directory. Don't put anything that isn't disposable.
   * Must be set before `app.whenReady()` (https://www.electronjs.org/docs/latest/api/app#appsetpathname-path)
   */
  ElectronSessionDirectory: join(
    DATA_ROOT,
    isDev() ? "electron-session-dev" : "electron-session",
  ),
};

const Defaults = {
  Window: {
    Width: 1000,
    Height: 700,
    TitlebarColor: "#13131300",
    TitlebarSymbolColor: "#FFFFFF",
    TitlebarHeight: 48,
    BackgroundColor: "#000000",
    TrafficLightPosition: { x: 15, y: 15 },
    Icon: "../resources/darkwrite_icon.png",
  },
  WorkspaceManagerWindow: {
    Width: 540,
    Height: 640,
  },
};

const Development = {
  DevServerUrl: process.env.ELECTRON_RENDERER_URL ?? "http://localhost:5173",
};

const Runtime = {
  PreloadScript: "preload.js",
  WebcontentsHtml: "../index.html",
};

const Config = {
  Links,
  Workspace,
  AppData,
  Defaults,
  Development,
  Runtime,
};

export default Config;
