import os from "node:os";
import { join } from "node:path";
import {
  DwError,
  type DwResultAsync,
  type IBackupAPI,
} from "@darkwrite/common";
import { app, dialog } from "electron";
import log from "electron-log";
import extract from "extract-zip";
import fse from "fs-extra";
import { okAsync, ResultAsync } from "neverthrow";
import { zip } from "zip-a-folder";
import { type HandlerImplements, handler } from "@/types";
import { db as DB } from "../db";
import { rmIfExists } from "../lib/fs";
import { logError } from "../lib/log";
import {
  BACKUP_CACHE_DIR,
  DATA_DIR,
  DATA_SNAPSHOT_DIR,
  EXPORTER_CACHE_DIR,
  RESTORE_CACHE_DIR,
} from "../lib/paths";
import { saveFile } from "./dialog";

/**
 * @deprecated
 * APIs to perform a complete workspace export.
 * To export the entire workspace, a cache must be initialized first.
 * After the cache is ready, HTML documents sent from the renderer are stored in this cache directory.
 * When all documents are cached, `finishExport()` method compresses the cache directory and shows a save dialog.
 * Following the save operation, the cache directory gets cleared.
 */
export const HTMLExporterAPI = {
  async initializeExporterCache() {
    try {
      await rmIfExists(EXPORTER_CACHE_DIR);
      await fse.ensureDir(EXPORTER_CACHE_DIR);
    } catch (error) {
      logError(error);
    }
  },
  async pushToExporterCache(filename: string, content: string) {
    if (!(await fse.pathExists(EXPORTER_CACHE_DIR))) {
      throw new Error("Export cache was not initialized.");
    }
    await fse.writeFile(join(EXPORTER_CACHE_DIR, filename), content);
  },
  async finishExport() {
    try {
      if (!(await fse.pathExists(EXPORTER_CACHE_DIR))) {
        throw new Error("Export cache was not initialized.");
      }
      const { canceled, path } = await saveFile({
        buttonLabel: "Export",
        title: "Save your notes",
        defaultPath: "Workspace.zip",
      });
      if (canceled || !path) return;
      await zip(EXPORTER_CACHE_DIR, path);
      await fse.rm(EXPORTER_CACHE_DIR, { recursive: true, force: true });
    } catch (error) {
      logError(error);
    }
  },
};

/** @deprecated */
export const BackupAPI = {
  /** @deprecated */
  async backup() {
    try {
      // initialize empty cache directory
      await rmIfExists(BACKUP_CACHE_DIR);
      await fse.ensureDir(BACKUP_CACHE_DIR);

      // copy user data
      await fse.copy(DATA_DIR, BACKUP_CACHE_DIR);

      const saveResult = await saveFile({
        buttonLabel: "Export",
        title: "Backup your data",
        defaultPath: `darkwrite-backup-${new Date().toDateString()}.zip`,
      });
      if (saveResult.canceled || !saveResult.path) return;
      await zip(BACKUP_CACHE_DIR, saveResult.path);
      await fse.rm(BACKUP_CACHE_DIR, { recursive: true, force: true });
    } catch (error) {
      logError(error);
    }
  },
  /** @deprecated */
  async restore(archivePath: string) {
    let didRename = false;
    DB.$client.close();
    try {
      await rmIfExists(RESTORE_CACHE_DIR);
      await extract(archivePath, { dir: RESTORE_CACHE_DIR });

      const isValidBackup =
        (await fse.exists(join(RESTORE_CACHE_DIR, "darkwrite.db"))) &&
        (await fse.exists(join(RESTORE_CACHE_DIR, "settings.json")));
      if (!isValidBackup)
        throw new Error(
          "This file does not appear to be a valid backup archive.",
        );

      // before we do anything else, we will rename the old directory so we can rollback if something goes wrong.
      try {
        await fse.move(DATA_DIR, DATA_SNAPSHOT_DIR, {
          overwrite: true,
        });
      } catch {
        /*empty*/
      }
      didRename = true;

      await fse.ensureDir(DATA_DIR);
      await fse.copy(RESTORE_CACHE_DIR, DATA_DIR, { overwrite: true });

      dialog.showMessageBoxSync({
        message:
          os.type() === "Linux"
            ? "We restored your backup. Darkwrite needs to relaunch for the changes to take effect."
            : "We restored your backup, we will relaunch Darkwrite for the changes to take effect.",
      });
      app.relaunch();
      app.exit();
    } catch (error) {
      log.error("!!! Restore failed. Rolling back...");
      logError(error);
      if (didRename) {
        await fse.move(DATA_SNAPSHOT_DIR, DATA_DIR, {
          overwrite: true,
        });
      }
      DB.$client.reconnect();
      dialog.showMessageBoxSync({
        type: "error",
        message:
          "Something went wrong while restoring your backup. Your current data won't be affected.\n" +
          (error instanceof Error ? error.message : ""),
      });
    }
  },
};

/** @deprecated */
function beginHtmlExport() {
  return ResultAsync.fromSafePromise(HTMLExporterAPI.initializeExporterCache());
}

/** @deprecated */
function addHtml(filename: string, content: string): DwResultAsync<void> {
  return ResultAsync.fromPromise(
    HTMLExporterAPI.pushToExporterCache(filename, content),
    () => DwError.new("Not ready to export HTML files."),
  );
}

/** @deprecated */
function finishHtmlExport() {
  return ResultAsync.fromSafePromise(HTMLExporterAPI.finishExport());
}

/** @deprecated */
function createBackup() {
  return ResultAsync.fromSafePromise(BackupAPI.backup());
}

/** @deprecated */
function restoreBackup(archivePath: string) {
  return ResultAsync.fromSafePromise(BackupAPI.restore(archivePath));
}

function chooseBackupArchive() {
  const result = dialog.showOpenDialogSync({
    title: "Choose a backup",
    filters: [{ extensions: ["zip"], name: "Zip archive" }],
    properties: ["openFile", "dontAddToRecent"],
  });
  if (!result) return okAsync(null);
  else return okAsync(result[0]);
}

export const BackupApiBridge: HandlerImplements<IBackupAPI> = {
  initCache: handler(beginHtmlExport),
  pushFile: handler(addHtml),
  finishExport: handler(finishHtmlExport),
  chooseArchive: handler(chooseBackupArchive),
  performBackup: handler(createBackup),
  restoreBackup: handler(restoreBackup),
};
