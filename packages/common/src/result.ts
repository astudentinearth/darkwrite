import type { DwErrorCode as NAPICodes } from "@darkwrite/napi";
import { err, errAsync, ok, type Result, ResultAsync } from "neverthrow";
import z from "zod";
import type { LooseString } from "./ts-util";

export type DwErrorCode = `${NAPICodes}`;
export type LooseErrorCode = LooseString<DwErrorCode>;

const DW_ERROR_GENERIC: DwErrorCode = "DW_GENERIC_FAILURE";

export const DwErrorSchema = z.object({
  message: z.string(),
  cause: z.string().optional(),
  code: z.string(),
});

export type DwError = z.output<typeof DwErrorSchema> & { code: LooseErrorCode };
export const DwError = {
  stringify: (e: DwError) => `${e.message}${e.cause ? `\n${e.cause}` : ""}`,
  stringifyOrElse: (error: unknown, fallback: string) =>
    validateSchema(DwErrorSchema)(error).match(
      DwError.stringify,
      () => fallback,
    ),
  new: (
    message: string,
    cause?: string,
    code: DwErrorCode = DW_ERROR_GENERIC,
  ) => ({ message, cause, code }) satisfies DwError,
};

/** @deprecated use `DwError.new` instead. */
export const buildDwError = (message: string, cause?: string) =>
  DwError.new(message, cause);

export const errMatches = (err: DwError, code: DwErrorCode) =>
  err.code === code;

export const dwErr = <T = never>(
  message: string,
  cause?: string,
  code: DwErrorCode = DW_ERROR_GENERIC,
) => err<T, DwError>(DwError.new(message, cause, code));
export const dwErrAsync = <T = never>(
  message: string,
  cause?: string,
  code: DwErrorCode = DW_ERROR_GENERIC,
) => errAsync<T, DwError>(DwError.new(message, cause, code));

export type DwResult<T> = Result<T, DwError>;
export type DwResultAsync<T> = ResultAsync<T, DwError>;

export function errOnUndefined<E>(error: E) {
  return <T>(predicate: T | undefined) =>
    predicate !== undefined ? ok(predicate) : err<T, E>(error);
}

export function firstOrErr<E>(error: E) {
  return <T>(arr: T[]) => (arr.at(0) ? ok(arr[0]) : err<T, E>(error));
}

export function okVoid() {
  return ok();
}

export type SerializedResult<T, E> =
  | {
      isOk: true;
      value: T;
    }
  | { isOk: false; error: E };

export function serializeResult<T, E>(
  result: Result<T, E>,
): SerializedResult<T, E> {
  return result.isOk()
    ? { isOk: true, value: result.value }
    : { isOk: false, error: result.error };
}

export async function serializeResultAsync<T, E>(
  resultAsync: ResultAsync<T, E>,
): Promise<SerializedResult<T, E>> {
  return serializeResult(await resultAsync);
}

export function hydrateResult<T, E>(
  serialized: SerializedResult<T, E>,
): Result<T, E> {
  return serialized.isOk
    ? ok<T, E>(serialized.value)
    : err<T, E>(serialized.error);
}

export function hydrateResultAsync<T, E>(
  serialized: Promise<SerializedResult<T, E>>,
): ResultAsync<T, E> {
  const r = ResultAsync.fromPromise(
    (async () => {
      const result = await serialized;
      if (result.isOk) return result.value;
      else throw result.error;
    })(),
    (e) => e as E,
  );
  return r;
}

// biome-ignore lint/suspicious/noExplicitAny: variadic function
export type ExtractResultTypes<F extends (...args: any[]) => any> =
  Awaited<ReturnType<F>> extends Result<infer T, infer E> ? [T, E] : never;

export function validateSchema<T extends z.ZodType>(schema: T) {
  return (data: unknown) => {
    const result = schema.safeParse(data);
    if (result.success) return ok(result.data);
    else
      return dwErr(
        "Schema validation failed.",
        result.error.issues
          .map((issue) => `${issue.path.join(".")}:${issue.message}`)
          .join("\n"),
      );
  };
}

/** Use for irrecoverable programming errors. (eg. service got an undefined db instance) */
export function panic(message: string): never {
  throw new Error(`PANIC: ${message}`);
}
