import { DwErrorCode, type DwResult, dwErr } from "@darkwrite/common";
import { ok } from "neverthrow";
import * as toml from "smol-toml";

export const parseToml = (str: string): DwResult<toml.TomlTable> => {
  try {
    return ok(toml.parse(str));
  } catch (e) {
    return dwErr("Failed to parse TOML.", String(e), DwErrorCode.ParseError);
  }
};

export const stringifyToml = (obj: unknown) => toml.stringify(obj);
