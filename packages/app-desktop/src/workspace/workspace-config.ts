import {
  DwError,
  DwErrorCode,
  mapCode,
  validateSchema,
  WorkspaceConfigSchema,
  type WorkspaceConfig as WorkspaceConfigType,
} from "@darkwrite/common";
import Config from "@/config";
import { readFileUtf8, writeFileUtf8 } from "@/lib/fs";
import { parseToml, stringifyToml } from "@/lib/toml";

export type WorkspaceConfig = WorkspaceConfigType;

const invalidConfigMapper = (e: DwError) =>
  DwError.new(
    `Failed to parse workspace manifest.`,
    DwError.stringify(e),
    DwErrorCode.InvalidManifest,
  );

export const WorkspaceConfig = {
  /**
   * Read and parse a workspace configuration from path.
   * @errors `DwErrorCode.InvalidManifest` if the configuration is ill formed.
   * @returns `WorkspaceConfig` if successfully read and parsed.
   */
  read: (path: string) =>
    readFileUtf8(path)
      .andThen(parseToml)
      .andThen(validateSchema(WorkspaceConfigSchema))
      .mapErr(mapCode(DwErrorCode.ParseError, invalidConfigMapper))
      .mapErr(mapCode(DwErrorCode.SchemaValidationError, invalidConfigMapper)),

  /**
   * Serializes and saves a workspace configuration to path.
   * @remarks invalid TOML objects will throw.
   */
  write: (path: string, config: WorkspaceConfig) =>
    writeFileUtf8(path, stringifyToml(config)).mapErr((e) =>
      DwError.new(
        "Failed to save workspace configuration.",
        DwError.stringify(e),
        e.code,
      ),
    ),

  default: (): WorkspaceConfig => ({
    version: Config.Workspace.CurrentRevision,
  }),
};
