import { join, normalize } from "node:path";
import Config from "@/config";
import { ensureDirs, isDirEmpty } from "@/lib/fs";

export function WorkspaceFs(_root: string) {
  const rootDir = normalize(_root);
  const dataDir = join(rootDir, Config.Workspace.DataDirectory);

  const pathFromRoot = (path: string) => join(rootDir, path);
  const pathFromData = (path: string) => join(dataDir, path);

  /**
   * Creates default directories for the workspace if they do not exist.
   */
  const initialize = () => ensureDirs(rootDir, dataDir);

  const isDataDirectoryEmpty = () => isDirEmpty(dataDir);

  const manifestPath = join(rootDir, Config.Workspace.ManifestPath);
  const dbPath = join(rootDir, Config.Workspace.DatabasePath);

  return {
    rootDir,
    dataDir,
    initialize,
    isDataDirectoryEmpty,
    pathFromData,
    pathFromRoot,
    manifestPath,
    dbPath,
  };
}

export type WorkspaceFs = ReturnType<typeof WorkspaceFs>;
