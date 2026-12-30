import { DwError } from "@darkwrite/common";
import log from "electron-log";

/**
 * Logs a native JS error of unknown type. If the type is not a JS Error,
 * the fallback message will be printed.
 */
export function logError(error: unknown, fallbackMessage = "Unknown error.") {
  if (error instanceof Error) log.error(error.message, error.stack);
  log.error(fallbackMessage);
}

/**
 * Logs a `DwError`.
 *
 * > Tip: use warn for errors that can be ignored (non-essential operations)
 * @param error
 * @param level whether to log as an error or a warning. Default: `"error"`
 */
export function logDwError(error: DwError, level: "error" | "warn" = "error") {
  const str = DwError.stringify(error);
  if (level === "error") log.error(str);
  else log.warn(str);
}

export default log;
