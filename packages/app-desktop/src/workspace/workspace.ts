import { DwErrorCode, dwErrAsync } from "@darkwrite/common";
import _ from "lodash";
import { okAsync, safeTry } from "neverthrow";
import Config from "@/config";
import { WorkspaceConfig } from "./workspace-config";
import { WorkspaceFs } from "./workspace-fs";

function Workspace(initialConfig: WorkspaceConfig, fs: WorkspaceFs) {
  let config = initialConfig;

  const getConfig = (): WorkspaceConfig => _.cloneDeep(config);

  /** Updates the configuration for this workspace and persists it to disk.
   *  If the configuration cannot be saved, it does not take effect. */
  const setConfig = (newConfig: WorkspaceConfig) =>
    WorkspaceConfig.write(fs.manifestPath, newConfig).map(() => {
      config = _.cloneDeep(newConfig);
    });

  return {
    getConfig,
    setConfig,
  };
}

export type Workspace = ReturnType<typeof Workspace>;

/**
 * Opens a workspace at the given path, and initializes it if it's a new workspace.
 * @remarks the directory structure will be created recursively (`mkdir -p` style) if it does not exist.
 * @param path target directory
 * @returns a `Workspace` instance
 *
 * # Errors
 * - `DwErrorCode.WorkspaceDowngrade` if the workspace manifest version is newer than the current Darkwrite version.
 * - `DwErrorCode.InvalidManifest` if the workspace manifest is ill-formed.
 * - `DwErrorCode.IoError` if there was an error reading or writing files.
 */
export const openWorkspace = (path: string) =>
  safeTry(async function* () {
    const fs = WorkspaceFs(path);
    yield* fs.initialize(); // ensure directories exist

    // initialize the workspace first

    if (yield* fs.isDataDirectoryEmpty()) {
      yield* WorkspaceConfig.write(fs.manifestPath, WorkspaceConfig.default());
    }

    const config = yield* WorkspaceConfig.read(fs.manifestPath);

    if (config.version > Config.Workspace.CurrentRevision)
      return dwErrAsync(
        "This workspace belongs to a newer version of Darkwrite",
        undefined,
        DwErrorCode.WorkspaceDowngrade,
      );

    return okAsync(Workspace(config, fs));
  });
