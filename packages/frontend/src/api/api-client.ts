import {
  type CheckUpdateFn,
  hydrateResultAsync,
  type IBackupAPI,
  type IDesktopAPI,
  type IEmbedAPI,
  type IFileLinkAPI,
  type INoteAPI,
  type IOnboardingAPI,
  type ISettingsAPI,
  type IThemeAPI,
  type IWorkspaceAPI,
  type WorkspaceManagerIPCBridge,
} from "@darkwrite/common";
import _ from "lodash";
import { EmbedAdapter } from "./local/embed-local-adapter";

function resultHydrationMiddleware<T>(api: T) {
  const clone = _.cloneDeepWith(api, (value) => {
    if (_.isFunction(value))
      return (...args: unknown[]) => hydrateResultAsync(value(...args));
    else return undefined;
  });
  return clone as T; // there's no way we are convincing TypeScript here.
}

// biome-ignore lint/complexity/noStaticOnlyClass: we want this as a namespace
export class DarkwriteAPIClient {
  static note: INoteAPI;
  static embed: IEmbedAPI;
  static workspace: IWorkspaceAPI;
  static settings: ISettingsAPI;
  static theme: IThemeAPI;
  static desktop: IDesktopAPI;
  static onboarding: IOnboardingAPI;
  static backup: IBackupAPI;
  static fileLink: IFileLinkAPI;
  static checkUpdate: CheckUpdateFn;

  static initialize() {
    if (!window.api) return;
    const api = resultHydrationMiddleware(window.api);
    DarkwriteAPIClient.note = api.note;
    DarkwriteAPIClient.workspace = api.workspace;
    DarkwriteAPIClient.settings = api.settings;
    DarkwriteAPIClient.embed = EmbedAdapter(api.embed);
    DarkwriteAPIClient.theme = api.theme;
    DarkwriteAPIClient.desktop = api.desktop;
    DarkwriteAPIClient.onboarding = api.onboarding;
    DarkwriteAPIClient.backup = api.backup;
    DarkwriteAPIClient.fileLink = api.fileLink;
    DarkwriteAPIClient.checkUpdate = api.checkUpdate;
  }
}

export let WorkspaceManagerAPIClient: WorkspaceManagerIPCBridge;

export const initializeWorkspaceManagerApi = () => {
  if (!window.workspaceManagerApi) return;
  WorkspaceManagerAPIClient = resultHydrationMiddleware(
    window.workspaceManagerApi,
  );
};
