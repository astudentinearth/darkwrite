import { DwError, DwErrorCode, dwErr, mapCode } from "./result";

describe(mapCode.name, () => {
  it("it should map a matching code", () => {
    const expected = DwError.new("bar", undefined, DwErrorCode.UnknownError);
    const result = dwErr("foo", undefined, DwErrorCode.IoError).mapErr(
      mapCode(DwErrorCode.IoError, expected),
    );
    expect(result._unsafeUnwrapErr()).toStrictEqual(expected);
  });

  it("maps a matching code using a mapper function", () => {
    const original = dwErr("foo", undefined, DwErrorCode.IoError);
    const expected = DwError.new("bar", undefined, DwErrorCode.UnknownError);
    const mapper = vi.fn(() => expected);

    const result = original.mapErr(mapCode(DwErrorCode.IoError, mapper));

    expect(mapper).toHaveBeenCalledWith(original._unsafeUnwrapErr());
    expect(result._unsafeUnwrapErr()).toBe(expected);
  });

  it("passes through a non-matching error without calling the mapper", () => {
    const original = dwErr("foo", undefined, DwErrorCode.IoError);
    const mapper = vi.fn((error: DwError) => error);

    const result = original.mapErr(mapCode(DwErrorCode.UnknownError, mapper));

    expect(mapper).not.toHaveBeenCalled();
    expect(result._unsafeUnwrapErr()).toBe(original._unsafeUnwrapErr());
  });
});
