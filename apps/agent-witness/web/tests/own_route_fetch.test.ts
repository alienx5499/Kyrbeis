// Pins how the browser calls to the app's own routes turn each failure into an error.
import { ApiError, FIXED_ERROR } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { getSandbox, postSandbox } from "../src/lib/sandbox/client.js";
import { fetchAction, fetchActions, fetchSessions } from "../src/lib/webFetch.js";

const answer = (status: number, body: string) =>
  (async () => new Response(body, { status })) as unknown as typeof fetch;
const down = (async () => {
  throw new TypeError("fetch failed");
}) as unknown as typeof fetch;
const FAILURES: Array<[string, typeof fetch]> = [
  ["a network failure", down],
  ["a non-JSON body", answer(200, "<html>")],
  ["a 4xx JSON error body", answer(400, '{"error":"bad_request","message":"Bad query."}')],
  ["a 5xx", answer(502, '{"error":"network","message":"x"}')],
  ["a non-JSON 5xx", answer(500, "oops")],
];

describe("route fetches for the home page", () => {
  for (const [name, impl] of FAILURES) {
    it(`throw the fixed error itself on ${name}`, async () => {
      await expect(fetchAction("a", impl)).rejects.toBe(FIXED_ERROR);
      await expect(fetchActions("s", 0, impl)).rejects.toBe(FIXED_ERROR);
      await expect(fetchSessions(0, impl)).rejects.toBe(FIXED_ERROR);
    });
  }
  it("send a plain GET and return any JSON body unchecked", async () => {
    const seen: unknown[][] = [];
    const impl = (async (...args: unknown[]) => {
      seen.push(args);
      return new Response("[1]");
    }) as unknown as typeof fetch;
    expect(await fetchSessions(3, impl)).toEqual([1]);
    expect(seen).toHaveLength(1);
    expect(seen[0]?.[0]).toBe("/witness/api/sessions?offset=3");
    expect(seen[0]?.[1]).toBeUndefined();
  });
});

describe("sandbox route fetches", () => {
  for (const [name, impl] of FAILURES.filter(([n]) => !n.includes("4xx"))) {
    it(`getSandbox throws the fixed error itself on ${name}`, async () => {
      await expect(getSandbox("x", impl)).rejects.toBe(FIXED_ERROR);
    });
  }
  it("getSandbox throws the fixed error itself on a 4xx JSON error body or a non-object", async () => {
    await expect(
      getSandbox("x", answer(404, '{"error":"unknown_ledger","message":"m"}')),
    ).rejects.toBe(FIXED_ERROR);
    await expect(getSandbox("x", answer(200, "null"))).rejects.toBe(FIXED_ERROR);
  });
  it("postSandbox throws the fixed error itself on a network failure, non-JSON or non-object body", async () => {
    await expect(postSandbox(down)).rejects.toBe(FIXED_ERROR);
    await expect(postSandbox(answer(500, "oops"))).rejects.toBe(FIXED_ERROR);
    await expect(postSandbox(answer(500, "[]"))).rejects.toBe(FIXED_ERROR);
  });
  it("postSandbox maps a known 4xx code to its handwritten line", async () => {
    const e = await postSandbox(
      answer(429, '{"error":"sandbox_rate_limited","message":"raw"}'),
    ).catch((x: unknown) => x);
    expect(e).toEqual(
      new ApiError(
        "sandbox_rate_limited",
        "You've made a lot of sandboxes this hour. Try again a little later.",
      ),
    );
  });
  it("postSandbox maps an unknown 5xx code to a fresh network error", async () => {
    const e = await postSandbox(answer(502, '{"error":"weird","message":"raw"}')).catch(
      (x: unknown) => x,
    );
    expect(e).toEqual(
      new ApiError(
        "network",
        "The night crew can't reach the ledger right now. Try again in a minute.",
      ),
    );
    expect(e).not.toBe(FIXED_ERROR);
  });
  it("postSandbox sends a POST to the sandbox route", async () => {
    const seen: unknown[][] = [];
    const impl = (async (...args: unknown[]) => {
      seen.push(args);
      return new Response('{"id":"sb1"}');
    }) as unknown as typeof fetch;
    expect(await postSandbox(impl)).toEqual({ id: "sb1" });
    expect(seen).toEqual([["/witness/api/sandbox", { method: "POST" }]]);
  });
});
