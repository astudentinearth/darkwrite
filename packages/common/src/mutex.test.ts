import { Mutex, withTimeout } from "async-mutex";
import { okAsync } from "neverthrow";
import { runExclusive } from "./mutex";
import { DwErrorCode, Panic, panic } from "./result";

describe(runExclusive.name, () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("returns a result", async () => {
    const mutex = new Mutex();
    const result = await runExclusive(mutex, () => okAsync("foo"));
    expect(result._unsafeUnwrap()).toBe("foo");
    expect(mutex.isLocked()).toBe(false);
  });

  it("should handle cancellation", async () => {
    const mutex = new Mutex();
    await mutex.acquire(); // we'll spawn the task and cancel it

    const result = runExclusive(mutex, () => okAsync("foo"));
    mutex.cancel();

    expect((await result)._unsafeUnwrapErr().code).toBe(
      DwErrorCode.TaskAborted,
    );
  });

  it("should handle timeouts", async () => {
    const mutex = withTimeout(new Mutex(), 1000);
    await mutex.acquire(); // task will time out

    const result = runExclusive(mutex, () => okAsync("foo"));
    vi.advanceTimersByTime(1000);

    expect((await result)._unsafeUnwrapErr().code).toBe(
      DwErrorCode.TaskTimeout,
    );
  });

  it("should propagate panics", async () => {
    const mutex = new Mutex();
    await expect(() =>
      runExclusive(mutex, () => {
        panic("oops");
      }),
    ).rejects.toThrow(Panic);
    expect(mutex.isLocked()).toBe(false);
  });
});
