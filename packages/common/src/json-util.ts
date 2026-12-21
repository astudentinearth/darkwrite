import { ok } from "neverthrow";
import { DwErrorCode, type DwResult, dwErr } from "./result";

export function parseJson<T>(str: string): DwResult<T> {
  try {
    return ok(JSON.parse(str) as T);
  } catch (e) {
    if (!(e instanceof Error))
      return dwErr("Failed to parse JSON.", undefined, DwErrorCode.ParseError);
    return dwErr("Failed to parse JSON.", e.message, DwErrorCode.ParseError);
  }
}
