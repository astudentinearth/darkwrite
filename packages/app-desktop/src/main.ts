import { app } from "electron";
import Config from "./config";
import { initv2 } from "./init";

const lock = app.requestSingleInstanceLock();

if (!lock) {
  app.quit();
} else {
  // We change the session data directory to avoid polluting user data any further
  app.setPath("sessionData", Config.AppData.ElectronSessionDirectory);
  app.whenReady().then(initv2);
}
