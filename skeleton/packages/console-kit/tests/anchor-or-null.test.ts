import { describe, expect, it } from "vitest";
import { type AnchorJson, ApiError, anchorOrNull } from "../src/index.js";

const anchor = { state: "pending" } as unknown as AnchorJson;

describe("anchorOrNull: a missing anchor means none yet", () => {
  it("passes an anchor through", async () => {
    expect(await anchorOrNull(Promise.resolve(anchor))).toBe(anchor);
  });

  it("maps unknown_anchor to null", async () => {
    expect(await anchorOrNull(Promise.reject(new ApiError("unknown_anchor", "none")))).toBeNull();
  });

  it("rethrows every other error", async () => {
    const e = new ApiError("network", "down");
    await expect(anchorOrNull(Promise.reject(e))).rejects.toBe(e);
  });
});
