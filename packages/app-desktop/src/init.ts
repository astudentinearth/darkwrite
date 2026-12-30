import path, { join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  type DarkwriteIPCBridge,
  type DarkwriteUserSettings,
  type DwError,
  panic,
} from "@darkwrite/common";
import { app, BrowserWindow, dialog, protocol, shell } from "electron";
import log from "electron-log/main.js";
import { okAsync, safeTry } from "neverthrow";
import { embedProtocolHandler } from "@/embed/embed-protocol-handler";
import { BackupApiBridge } from "./api/backup.electron";
import Config from "./config";
import { setupCsp } from "./csp";
import { db, initDatabase, migrateDatabaseOrExit } from "./db";
import { initDevtools } from "./debug/server";
import { EmbedAPI } from "./embed/embed.handler";
import { EmbedService } from "./embed/embed.service";
import { initI18n, setLanguage } from "./i18n";
import { setupAPI } from "./ipc/api";
import { ApiScope } from "./ipc/ipc-shared";
import { SettingsAPI } from "./ipc/settings.handler";
import { EmbedFileStore } from "./lib/blob-store";
import { DesktopApiBridge } from "./lib/desktop-integration";
import { isDev } from "./lib/dev";
import { DocumentFileStore } from "./lib/document-store";
import { ensureDirs } from "./lib/fs";
import { CURRENT_VERSION, OnboardingService } from "./lib/onboarding-state";
import { Paths } from "./lib/paths";
import { updateCheckHandler } from "./lib/update";
import { FileLinkAPI } from "./link/file-link.handler";
import { FileLinkService } from "./link/file-link.service";
import { initAppMenu, showAppMenu } from "./menu";
import { webcontentsUrl } from "./metadata.json";
import { NoteAPI } from "./note/note.handler";
import { NoteService } from "./note/note.service";
import { NoteQueryService } from "./note/note-query.service";
import { DocumentService } from "./service/document.service";
import { SettingsService } from "./settings/settings.service";
import { ThemeAPI } from "./theme/theme.handler";
import { ThemeService } from "./theme/theme.service";
import { type HandlerImplements, handler } from "./types";
import {
  constructWindow,
  setupWindowEvents as setupBrowserWindowEvents,
} from "./window";
import {
  WorkbenchManager,
  WorkspaceManagerApiBridge,
} from "./workspace/workbench-manager";
import { WorkspaceAPI } from "./workspace/workspace.handler";
import { WorkspaceService } from "./workspace/workspace.service";
import { WorkspaceManager } from "./workspace/workspace-manager";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const DEV_SERVER_URL =
  process.env.ELECTRON_RENDERER_URL ?? "http://localhost:5173";

let win: BrowserWindow | null;

const bail = (msg: string | DwError): never => {
  log.error("== INITIALIZATION FAILURE ==");
  dialog.showErrorBox(
    "Darkwrite failed to start", //FIXME localization
    typeof msg === "string" ? msg : `${msg.message} cause:${String(msg.cause)}`, //FIXME use DwError.stringify()
  );
  app.quit();
  panic(typeof msg === "string" ? msg : `${msg.message} cause:${msg.cause}`);
};

/** @deprecated we no longer have a "main window" */
async function showMainWindow(
  settings: DarkwriteUserSettings,
  background: string,
) {
  win = new BrowserWindow(constructWindow(settings, background));

  setupBrowserWindowEvents(win);

  win.webContents.setWindowOpenHandler(({ url }) => {
    shell.openExternal(url);
    return { action: "deny" };
  });
  setupCsp();
  if (isDev()) {
    await win.loadURL(DEV_SERVER_URL);
  } else {
    win.loadFile(join(__dirname, webcontentsUrl));
  }
  initAppMenu();
}

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") {
    app.quit();
    win = null;
  }
});

app.on("second-instance", () => {
  const mainWindow = BrowserWindow.getAllWindows()[0];
  if (mainWindow) {
    if (mainWindow.isMinimized()) mainWindow.restore();
    mainWindow.focus();
  }
});

/** @deprecated will be removed in v2 */
export async function init() {
  log.initialize();
  log.transports.file.level = isDev() ? "debug" : "info";

  const onboardingService = OnboardingService(
    Paths.ONBOARD_FLAG_PATH,
    Paths.VERSION_FLAG_PATH,
  );

  const initializationResult = await Paths.initialize()
    .orElse((err) => bail(err))
    .map(initDatabase)
    .andThen(migrateDatabaseOrExit) // this intentionally shows an error box, quits, then throws if anything goes wrong.
    .orElse(() => panic("Database failed to migrate!"))
    .andThen(() => onboardingService.markVersionMigrated(CURRENT_VERSION));

  if (initializationResult.isErr()) {
    bail(initializationResult.error);
  }

  const documentStore = DocumentFileStore(Paths.NOTE_CONTENTS_DIR);
  const documentService = DocumentService(documentStore);
  const blobStore = EmbedFileStore();
  const embedService = EmbedService(db, blobStore);
  const workspaceService = WorkspaceService(db, documentService);
  const themeStore = DocumentFileStore(Paths.THEME_DIR);
  const settingsService = SettingsService(Paths.SETTINGS_PATH);
  const themeService = ThemeService(themeStore, settingsService.getSettings);
  const fileLinkService = FileLinkService(db);
  const noteQueryService = NoteQueryService(db);
  const noteService = NoteService(db, documentService);

  const apiBridge: HandlerImplements<DarkwriteIPCBridge> = {
    theme: ThemeAPI(themeService),
    desktop: DesktopApiBridge,
    fileLink: FileLinkAPI(fileLinkService),
    backup: BackupApiBridge,
    settings: SettingsAPI(settingsService, (settings) => {
      if (setLanguage(settings.client.language)) initAppMenu();
    }),
    embed: EmbedAPI(embedService),
    workspace: WorkspaceAPI(workspaceService),
    note: NoteAPI(noteService, noteQueryService, documentService),
    checkUpdate: updateCheckHandler,
    showAppMenu: handler(() => {
      showAppMenu();
      return okAsync();
    }),
    onboarding: onboardingService.ipcHandlers,
  };

  setupAPI(apiBridge, ApiScope.Workbench);

  await workspaceService
    .initializeDefaultWorkspace()
    .orElse(bail)
    .andThen(settingsService.loadFromFile);

  // must happen after settings are loaded and before the menu is built
  initI18n(settingsService.getSettings().client.language);

  //FIXME this protocol will be removed
  protocol.handle("embed", embedProtocolHandler(embedService));

  showMainWindow(
    settingsService.getSettings(),
    themeService.getDefaultWindowBackground(),
  );
  if (isDev()) initDevtools(1200);
  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0)
      showMainWindow(
        settingsService.getSettings(),
        themeService.getDefaultWindowBackground(),
      );
  });
}

export const initv2 = () =>
  safeTry(async function* () {
    log.initialize();
    log.transports.file.level = isDev() ? "debug" : "info";

    yield* ensureDirs(Config.AppData.ConfigDir);

    // FIXME: use TOML soon
    const settingsService = SettingsService(Paths.SETTINGS_PATH);
    yield* settingsService.loadFromFile();

    // must happen after settings are loaded and before the menu is built
    initI18n(settingsService.getSettings().client.language);

    const workspaceManager = WorkspaceManager({
      workspacesFilePath: Config.AppData.WorkspacesFile,
      workspacesFileBackupPath: Config.AppData.WorkspacesBackupFile,
    });

    const workbenchManager = WorkbenchManager(
      settingsService.getSettings,
      workspaceManager,
    );

    setupAPI(
      WorkspaceManagerApiBridge(workbenchManager),
      ApiScope.WorkspaceManager,
    );

    // stub
    setupAPI(
      {
        showAppMenu: handler(() => {
          showAppMenu();
          return okAsync();
        }),
      },
      ApiScope.Workbench,
    );

    setupCsp();
    initAppMenu();
    workbenchManager.showManager();

    return okAsync();
  }).mapErr(bail);
