// Pins how the browser proof fetch turns each failure into an error.
import { ApiError, FIXED_ERROR } from "@kyrbeis/console-kit";
import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchProof } from "../src/lib/webFetch.js";

afterEach(() => vi.unstubAllGlobals());

function answer(status: number, body: string): unknown[][] {
  const seen: unknown[][] = [];
  vi.stubGlobal("fetch", async (...args: unknown[]) => {
    seen.push(args);
    return new Response(body, { status });
  });
  return seen;
}

describe("fetchProof", () => {
  it("sends one GET to the proof route and returns the body", async () => {
    const seen = answer(200, '{"seq":2}');
    expect(await fetchProof(2, "d g")).toEqual({ seq: 2 });
    expect(seen).toEqual([["/invoices/api/proof?seq=2&digest=d%20g", { method: "GET" }]]);
  });
  it("throws the fixed error itself on a network failure", async () => {
    vi.stubGlobal("fetch", async () => {
      throw new TypeError("fetch failed");
    });
    await expect(fetchProof(1, "d")).rejects.toBe(FIXED_ERROR);
  });
  it("throws the fixed error itself on a non-JSON body", async () => {
    answer(200, "<html>");
    await expect(fetchProof(1, "d")).rejects.toBe(FIXED_ERROR);
    answer(500, "oops");
    await expect(fetchProof(1, "d")).rejects.toBe(FIXED_ERROR);
  });
  it("passes a 4xx JSON error body through as an ApiError", async () => {
    answer(400, '{"error":"bad_request","message":"digest is required"}');
    const e = await fetchProof(1, "d").catch((x: unknown) => x);
    expect(e).toEqual(new ApiError("bad_request", "digest is required"));
  });
  it("passes a 5xx JSON error body through as an ApiError", async () => {
    answer(
      502,
      `{"error":"network","message":"The night crew can't reach the ledger right now. Try again in a minute."}`,
    );
    const e = await fetchProof(1, "d").catch((x: unknown) => x);
    expect(e).toEqual(
      new ApiError(
        "network",
        "The night crew can't reach the ledger right now. Try again in a minute.",
      ),
    );
    expect(e).not.toBe(FIXED_ERROR);
  });
  it("throws the fixed error itself on an error body without a message", async () => {
    answer(500, '{"error":"x"}');
    await expect(fetchProof(1, "d")).rejects.toBe(FIXED_ERROR);
    answer(500, "null");
    await expect(fetchProof(1, "d")).rejects.toBe(FIXED_ERROR);
  });
  it("returns a non-object 200 body unchecked", async () => {
    answer(200, "7");
    expect(await fetchProof(1, "d")).toBe(7);
  });
});
