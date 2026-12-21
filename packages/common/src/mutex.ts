import {
  E_ALREADY_LOCKED,
  E_CANCELED,
  E_TIMEOUT,
  type MutexInterface,
} from "async-mutex";
import { ResultAsync } from "neverthrow";
import { DwError, DwErrorCode, type DwResultAsync } from "./result";

/**
 * Runs the given fallible async operation inside the provided mutex.
 * On any type of failure, locks are automatically released without any responsibility
 * for the caller.
 *
 * # Errors
 * - `DwErrorCode.TaskInProgress` if `E_ALREADY_LOCKED` is thrown for whatever reason. Normally this should not happen, but we are catching it anyway.
 * - `DwErrorCode.TaskAborted` if pending locks are cancelled on the mutex.
 * - `DwErrorCode.TaskTimeout` if your mutex has a timeout and it gets exceeded.
 *
 * **Non-mutex errors your callback throws will be treated as panics, and will get propagated.**
 */
export const runExclusive = <T>(
  mutex: MutexInterface,
  callback: () => DwResultAsync<T>,
) =>
  ResultAsync.fromPromise(
    mutex.runExclusive(async () => await callback()),
    (e) => {
      switch (e) {
        // this is thrown by `tryAcquire()`, we are catching it anyway.
        // it should normally not happen with this API
        case E_ALREADY_LOCKED:
          return DwError.new(
            "Task already in progress.",
            String(e),
            DwErrorCode.TaskInProgress,
          );

        // on mutex.cancel()
        case E_CANCELED:
          return DwError.new(
            "Task cancelled.",
            String(e),
            DwErrorCode.TaskAborted,
          );

        case E_TIMEOUT:
          return DwError.new(
            "Task timed out waiting for a lock.",
            String(e),
            DwErrorCode.TaskTimeout,
          );

        default:
          throw e; // this came from a panic or something we arent meant to handle
      }
    },
    // flatten the wrapped result
  ).andThen((result) => result);
