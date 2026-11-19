import { describe, expect, it } from "vitest";
import { ApiError, isRecord, MALFORMED, record, str } from "../src/index.js";

function thrown(f: () => unknown): unknown {
  try {
    f();
  } catch (e) {
    return e;
  }
  return undefined;
}

describe("shape guards", () => {
  it("isRecord accepts plain objects only", () => {
    expect(isRecord({})).toBe(true);
    expect(isRecord(null)).toBe(false);
    expect(isRecord([])).toBe(false);
    expect(isRecord("x")).toBe(false);
  });

  it("record throws the malformed ApiError for a non-object", () => {
    for (const bad of [null, [], 3, "x", undefined]) {
      const e = thrown(() => record(bad, "thing"));
      expect(e).toBeInstanceOf(ApiError);
      expect((e as ApiError).code).toBe("malformed");
      expect((e as ApiError).message).toBe(MALFORMED.message);
    }
    expect(record({ a: 1 }, "thing")).toEqual({ a: 1 });
  });

  it("str returns a string member and throws malformed otherwise", () => {
    expect(str({ k: "v" }, "k", "thing")).toBe("v");
    const e = thrown(() => str({ k: 1 }, "k", "thing"));
    expect((e as ApiError).code).toBe("malformed");
  });
});
