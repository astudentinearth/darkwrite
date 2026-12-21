import { DwErrorCode, dwErrAsync } from "@darkwrite/common";
import { okAsync, safeTry } from "neverthrow";
import Config from "@/config";
import { WorkspaceConfig } from "./workspace-config";
import { WorkspaceFs } from "./workspace-fs";

function Workspace(path: string, initialConfig: WorkspaceConfig) {
  const fs = WorkspaceFs(path);
  let config = initialConfig;

  const getConfig = () => config;

  /** Updates the configuration for this workspace and persists it to disk.
   *  If the configuration cannot be saved, it does not take effect. */
  const setConfig = (newConfig: WorkspaceConfig) =>
    WorkspaceConfig.write(fs.manifestPath, newConfig).map(() => {
      config = newConfig;
    });

  return {
    getConfig,
    setConfig,
  };
}

export type Workspace = ReturnType<typeof Workspace>;

const initializeWorkspace = (path: string) =>
  safeTry(async function* () {
    const fs = WorkspaceFs(path);
    yield* fs.initialize();

    if (!(yield* fs.isDataDirectoryEmpty()))
      return dwErrAsync(
        "Workspace data directory is not empty.",
        undefined,
        DwErrorCode.NonEmptyWorkspaceDataDir,
      );

    yield* WorkspaceConfig.write(fs.manifestPath, WorkspaceConfig.default());
    return okAsync();
  });

export const openWorkspace = (path: string) =>
  safeTry(async function* () {
    const fs = WorkspaceFs(path);
    if (yield* fs.isDataDirectoryEmpty()) yield* initializeWorkspace(path);

    const config = yield* WorkspaceConfig.read(fs.manifestPath);

    if (config.version > Config.Workspace.CurrentRevision)
      return dwErrAsync(
        "This workspace belongs to a newer version of Darkwrite",
        undefined,
        DwErrorCode.WorkspaceDowngrade,
      );

    return okAsync(Workspace(path, config));
  });
