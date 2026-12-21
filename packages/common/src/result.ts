import { err, errAsync, ok, type Result, ResultAsync } from "neverthrow";
import z from "zod";

/** Global blanket list of commonly used error codes. */
export enum DwErrorCode {
  InvalidManifest = "INVALID_MANIFEST",
  MissingManifest = "MISSING_MANIFEST",
  WorkspaceDowngrade = "WORKSPACE_DOWNGRADE",
  FsAccessDenied = "FS_ACCESS_DENIED",
  IoError = "IO_ERROR",
  NonEmptyWorkspaceDataDir = "NON_EMPTY_WORKSPACE_DATA_DIR",
  DatabaseError = "DATABASE_ERROR",
  /** Error that occurs when a schema validation fails. This is a generic code and you should
   *  map it to something more meaningful at the call site. */
  SchemaValidationError = "SCHEMA_VALIDATION_ERROR",
  /** You should probably add a new code instead of using this. Avoid unless the error is totally unknown. */
  UnknownError = "UNKNOWN_ERROR",
  /** Use this for JSON or TOML parsing errors. */
  ParseError = "PARSE_ERROR",
  /** A task is already working on this argument. */
  TaskInProgress = "TASK_IN_PROGRESS",
  /** Returned when all locks to a mutex has been cancelled. */
  TaskAborted = "TASK_ABORTED",
  TaskTimeout = "TASK_TIMEOUT",
}

export const DwErrorSchema = z.object({
  message: z.string(),
  cause: z.string().optional(),
  code: z.enum(DwErrorCode).default(DwErrorCode.UnknownError),
});

export type DwError = z.output<typeof DwErrorSchema>;
export const DwError = {
  stringify: (e: DwError) => `${e.message}${e.cause ? `\n${e.cause}` : ""}`,
  stringifyOrElse: (error: unknown, fallback: string) =>
    validateSchema(DwErrorSchema)(error).match(
      DwError.stringify,
      () => fallback,
    ),
  new: (message: string, cause?: string, code = DwErrorCode.UnknownError) =>
    ({ message, cause, code }) satisfies DwError,
};

export const dwErr = <T = never>(
  message: string,
  cause?: string,
  code: DwErrorCode = DwErrorCode.UnknownError,
) => err<T, DwError>(DwError.new(message, cause, code));
export const dwErrAsync = <T = never>(
  message: string,
  cause?: string,
  code: DwErrorCode = DwErrorCode.UnknownError,
) => errAsync<T, DwError>(DwError.new(message, cause, code));

export type DwResult<T> = Result<T, DwError>;
export type DwResultAsync<T> = ResultAsync<T, DwError>;

//===============================
// Utility functions

export function errOnUndefined<E>(error: E) {
  return <T>(predicate: T | undefined) =>
    predicate !== undefined ? ok(predicate) : err<T, E>(error);
}

export function firstOrErr<E>(error: E) {
  return <T>(arr: T[]) => (arr.at(0) ? ok(arr[0]) : err<T, E>(error));
}

/**
 * Generate a mapper function for use with `Result.mapErr` that only matches against a specific code. If the error code does
 * not match, the original error will be passed through.
 * @param code to match against
 * @param mapperOrObject a function that takes the original error and returns a new `DwError`, or a `DwError` object itself.
 * @returns a function that maps `DwError`
 */
export const mapCode =
  (code: DwErrorCode, mapperOrObject: DwError | ((e: DwError) => DwError)) =>
  (e: DwError) =>
    e.code === code
      ? typeof mapperOrObject === "function"
        ? mapperOrObject(e)
        : mapperOrObject
      : e;

/**
 * Generate a validator function with proper error handling.
 * @param schema any zod schema
 * @error DwError with code `DwErrorCode.SchemaValidationError`
 * @returns a validator that fits nicely in result chains.
 */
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
        DwErrorCode.SchemaValidationError,
      );
  };
}

/** @deprecated use an empty callback instead */
export function okVoid() {
  return ok();
}

//============================================
// Utilities to transfer results over the wire

// NOTE: We discovered that this is the simplest way to handle NAPI-RS calls without throwing an error (Either<A, B>). Use it when you need it!
/** A serialized result that can be sent over the wire. */
export type SerializedResult<T, E> =
  | {
      isOk: true;
      value: T;
    }
  | { isOk: false; error: E };

/** Serialize a synchronous Result into a SerializedResult. */
export function serializeResult<T, E>(
  result: Result<T, E>,
): SerializedResult<T, E> {
  return result.isOk()
    ? { isOk: true, value: result.value }
    : { isOk: false, error: result.error };
}

/** Serialize an asynchronous Result into a SerializedResult.
 *  **The result will be awaited!**
 */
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

/**
 * Error subclass used by `panic()`.
 * @remarks mainly used to verify panics in tests
 */
export class Panic extends Error {
  constructor(message: string) {
    super(`PANIC: ${message}`);
  }
}

/** Use for irrecoverable programming errors. (eg. service got an undefined db instance)
 *  **This will throw an actual JS error (`Panic`) and abort whatever you were doing. Use carefully.** */
export function panic(message: string): never {
  throw new Panic(message);
}
