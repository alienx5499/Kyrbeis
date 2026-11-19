import { describe, expect, it } from "vitest";
import { splitMinor } from "../src/index.js";

describe("splitMinor", () => {
  it("splits an integer string into sign, major digits and two minor digits", () => {
    expect(splitMinor("11800000")).toEqual({ negative: false, major: "118000", minor: "00" });
    expect(splitMinor("5")).toEqual({ negative: false, major: "0", minor: "05" });
    expect(splitMinor("-1234")).toEqual({ negative: true, major: "12", minor: "34" });
    expect(splitMinor("000123")).toEqual({ negative: false, major: "1", minor: "23" });
  });

  it("drops the sign of minus zero", () => {
    expect(splitMinor("-0")).toEqual({ negative: false, major: "0", minor: "00" });
    expect(splitMinor("-000")).toEqual({ negative: false, major: "0", minor: "00" });
  });

  it("returns null for anything that is not an integer string", () => {
    for (const bad of ["", "abc", "1.5", "--1", "1e3", " 1", "+1", "-"]) {
      expect(splitMinor(bad), bad).toBeNull();
    }
  });
});
