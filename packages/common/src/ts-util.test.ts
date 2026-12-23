import { isEnumMember } from "./ts-util";

describe(isEnumMember.name, () => {
  enum Test {
    A = "A",
    B = "B",
    C = "C",
  }
  it("checks if the value is an enum member", () => {
    for (const value of Object.values(Test))
      expect(isEnumMember(Test, value)).toBe(true);

    expect(isEnumMember(Test, "D")).toBe(false);
  });

  it("rejects non-string values", () => {
    expect(isEnumMember(Test, {})).toBe(false);
  });
});
