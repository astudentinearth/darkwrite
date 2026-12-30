import { normalize } from "node:path";
import { runExclusive, validateSchema } from "@darkwrite/common";
import { Mutex } from "async-mutex";
import log from "electron-log";
import { rename } from "fs-extra";
import _ from "lodash";
import { ok, safeTry } from "neverthrow";
import { z } from "zod";
import { fsResult, pathExists, readFileUtf8, writeFileUtf8 } from "@/lib/fs";
import { parseToml, stringifyToml } from "@/lib/toml";

export const KnownWorkspaceEntry = z.object({
  path: z.string(),
});

export const RecentWorkspacesFileSchema = z.object({
  version: z.number().default(1),
  workspaces: z.array(KnownWorkspaceEntry),
});

export type KnownWorkspaceEntry = z.infer<typeof KnownWorkspaceEntry>;
export type RecentWorkspacesFileSchema = z.infer<
  typeof RecentWorkspacesFileSchema
>;

export interface WorkspaceManagerOptions {
  /**
   * Fired with the current list of workspaces whenever them workspace list changes,
   * including when a workspace is added or removed.
   */
  onWorkspacesChanged?: (workspaces: KnownWorkspaceEntry[]) => unknown;
  workspacesFilePath: string;
  workspacesFileBackupPath: string;
}

export const defaultWorkspacesFile = () =>
  ({ version: 1, workspaces: [] }) satisfies RecentWorkspacesFileSchema;

/**
 * Maintains a list of recent workspaces.
 *
 * # Remarks
 * - Path deduplication is made against normalized paths, not actual filesystem
 * identity. That means a symbolic link and a canonical path looking at the same
 * directory are 2 different entries. Fileystem verifification is handled by the
 * `WorkbenchManager` module. */
export function WorkspaceManager({
  onWorkspacesChanged,
  workspacesFilePath,
  workspacesFileBackupPath,
}: WorkspaceManagerOptions) {
  const workspacesTomlMutex = new Mutex();

  let workspaces: KnownWorkspaceEntry[] = [];

  /** Saves the known workspace files to disk. */
  const save = (data: RecentWorkspacesFileSchema) =>
    runExclusive(workspacesTomlMutex, () =>
      writeFileUtf8(workspacesFilePath, stringifyToml(data)),
    );

  /**
   * Convert the state into the format we can save into a file.
   *
   * # Errors
   * `DwErrorCode.SchemaValidationError` if the state is invalid for whatever reason.
   */
  const serialize = () =>
    validateSchema(RecentWorkspacesFileSchema)({
      ...defaultWorkspacesFile(),
      workspaces,
    } satisfies RecentWorkspacesFileSchema);

  /** @returns a snapshot of the currently known workspaces. */
  const getWorkspaces = () => _.cloneDeep(workspaces);

  /** Update the current known workspace set and notify listeners. */
  const setWorkspaces = (w: KnownWorkspaceEntry[]) => {
    workspaces = _.cloneDeep(w);
    onWorkspacesChanged?.(getWorkspaces());
  };

  /**
   * Add the workspace with the given path to the known list of workspaces.
   * No changes will be made if the poth already exists.
   *
   * # Errors
   * - `DwErrorCode.IOError` if filesystem errors happen.
   *
   */
  const addWorkspace = (path: string) =>
    safeTry(async function* () {
      // keep list deduplicated
      if (workspaces.find((w) => w.path === normalize(path))) return ok();

      setWorkspaces([{ path: normalize(path) }, ...workspaces]);
      return serialize().asyncAndThen(save);
    });

  /**
   * Removes the given path/workspace from the list of known workspaces. No error will be returned if
   * the workspace does not exist.
   *
   * @param pathOrWorkspace
   * @returns `DwError` if saving fails.
   */
  const removeWorkspace = (pathOrWorkspace: KnownWorkspaceEntry | string) => {
    const path =
      typeof pathOrWorkspace === "string"
        ? pathOrWorkspace
        : pathOrWorkspace.path;
    setWorkspaces(getWorkspaces().filter((w) => w.path !== path));
    return serialize().asyncAndThen(save);
  };

  /**
   * Loads the list of known workspaces from `workspaces.toml`.
   * If the file does not exist, it will be created with defaults.
   * If the file is corrupt, the original file will be backed up
   * to `workspaces.toml.bak`, and defaults will be written.
   *
   * # Errors
   * - `DwErrorCode.IOError` if filesystem errors happen.
   */
  const init = () =>
    safeTry(async function* () {
      if (!(yield* pathExists(workspacesFilePath))) {
        yield* save(defaultWorkspacesFile());
      }

      const text = yield* readFileUtf8(workspacesFilePath);
      const parseResult = parseToml(text).andThen(
        validateSchema(RecentWorkspacesFileSchema),
      );

      // re-create the file after creating a backup
      if (parseResult.isErr()) {
        // backup the file
        yield* fsResult(rename(workspacesFilePath, workspacesFileBackupPath));
        yield* save(defaultWorkspacesFile());

        log.warn(
          `workspaces.toml contents invalid, initializing defaults. Original has been moved to ${workspacesFileBackupPath}.`,
        );

        return ok();
      }

      setWorkspaces(parseResult.value.workspaces);
      return ok();
    });

  return {
    init,
    getWorkspaces,
    addWorkspace,
    removeWorkspace,
  };
}

export type WorkspaceManager = ReturnType<typeof WorkspaceManager>;
