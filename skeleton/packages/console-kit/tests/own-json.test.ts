import { describe, expect, it } from "vitest";
import { FIXED_ERROR, fetchOwnJson } from "../src/index.js";

const answer = (status: number, body: string) =>
  (async () => new Response(body, { status })) as unknown as typeof fetch;

describe("fetchOwnJson reads one of the app's own routes", () => {
  it("returns ok and the parsed body", async () => {
    expect(await fetchOwnJson("/r", answer(200, '{"a":1}'))).toEqual({ ok: true, body: { a: 1 } });
    expect(await fetchOwnJson("/r", answer(404, '{"error":"e"}'))).toEqual({
      ok: false,
      body: { error: "e" },
    });
  });

  it("throws the fixed error itself on a network failure or a non-JSON body", async () => {
    const down = (async () => {
      throw new TypeError("fetch failed");
    }) as unknown as typeof fetch;
    await expect(fetchOwnJson("/r", down)).rejects.toBe(FIXED_ERROR);
    await expect(fetchOwnJson("/r", answer(500, "<html>"))).rejects.toBe(FIXED_ERROR);
  });

  it("passes the request options through", async () => {
    const seen: unknown[][] = [];
    const impl = (async (...args: unknown[]) => {
      seen.push(args);
      return new Response("{}");
    }) as unknown as typeof fetch;
    await fetchOwnJson("/r", impl, { method: "POST" });
    expect(seen).toEqual([["/r", { method: "POST" }]]);
  });
});
