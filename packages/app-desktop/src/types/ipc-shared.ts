// This file should not import things that
// would otherwise fail in a preload script.

import { isEnumMember } from "@darkwrite/common";

/**
 * Defines the scope of APIs a window has access to.
 * This is also used as the key to get the API skeleton
 * for a window in preload scripts.
 */
export enum ApiScope {
  /** The window gets APIs intended for a workbench window. It does
   * not get permissions to open arbitrary workspaces.
   */
  Workbench = "$WindowApiMode.Workbench",
  WorkspaceManager = "$WindowApiMode.WorkspaceManager",
}

export const ChannelPrefix: Record<ApiScope, string> = {
  [ApiScope.Workbench]: `${ApiScope.Workbench}:api`,
  [ApiScope.WorkspaceManager]: `${ApiScope.WorkspaceManager}:api`,
};

export const getChannelName = (channelPrefix: string, keyPath: string[]) =>
  channelPrefix.concat(".").concat(keyPath.join("."));

export const withApiScopeArg = (scope: ApiScope) => `--dw-api-scope=${scope}`;
export const extractApiScopeArg = (argv: string[]) => {
  const apiScope = argv
    .find((arg) => arg.startsWith("--dw-api-scope="))
    ?.split("=")[1];

  if (!apiScope || !isEnumMember(ApiScope, apiScope)) return null;
  return apiScope;
};
