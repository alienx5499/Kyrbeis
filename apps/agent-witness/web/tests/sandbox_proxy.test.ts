// The sandbox route forwards the visitor address to the API with the proxy key, so each visitor
// has their own rate limit. The key never reaches a response.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as sandboxRoute from "../src/app/api/sandbox/route.js";
import { createSandbox } from "../src/lib/sandbox/create.js";

const BASE = "https://api.example.test";
const KEY = "test-proxy-key-0123456789abcdef-0123";
const OK = () => new Response('{"sandbox_ledger_id":"sb1","notice":"n"}', { status: 200 });

function recorder(answer: () => Response = OK) {
  const seen: Headers[] = [];
  const fetchImpl = (async (_url: unknown, init?: RequestInit) => {
    seen.push(new Headers(init?.headers));
    return answer();
  }) as typeof fetch;
  return { fetchImpl, seen };
}

const post = (headers: Record<string, string> = {}) =>
  new Request("http://localhost/api/sandbox", { method: "POST", headers });

beforeEach(() => vi.stubEnv("KYRBEIS_API_URL", BASE));
afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

describe("createSandbox forwarding", () => {
  it("adds both headers when the address and key are given", async () => {
    const { fetchImpl, seen } = recorder();
    await createSandbox(BASE, fetchImpl, { ip: "203.0.113.7", key: KEY });
    expect(seen[0]?.get("x-kyrbeis-client-ip")).toBe("203.0.113.7");
    expect(seen[0]?.get("x-kyrbeis-proxy-key")).toBe(KEY);
  });

  it.each([
    ["no forward", undefined],
    ["no key", { ip: "203.0.113.7" }],
    ["no address", { key: KEY }],
    ["an empty key", { ip: "203.0.113.7", key: "" }],
  ])("adds neither header with %s", async (_name, forward) => {
    const { fetchImpl, seen } = recorder();
    await createSandbox(BASE, fetchImpl, forward);
    expect(seen[0]?.has("x-kyrbeis-client-ip")).toBe(false);
    expect(seen[0]?.has("x-kyrbeis-proxy-key")).toBe(false);
  });
});

describe("POST /api/sandbox forwarding", () => {
  it("forwards the first x-forwarded-for entry and the key", async () => {
    vi.stubEnv("SANDBOX_PROXY_KEY", KEY);
    const { fetchImpl, seen } = recorder();
    vi.stubGlobal("fetch", fetchImpl);
    await sandboxRoute.POST(post({ "x-forwarded-for": " 203.0.113.7 , 10.0.0.1" }));
    expect(seen[0]?.get("x-kyrbeis-client-ip")).toBe("203.0.113.7");
    expect(seen[0]?.get("x-kyrbeis-proxy-key")).toBe(KEY);
  });

  it("falls back to x-real-ip", async () => {
    vi.stubEnv("SANDBOX_PROXY_KEY", KEY);
    const { fetchImpl, seen } = recorder();
    vi.stubGlobal("fetch", fetchImpl);
    await sandboxRoute.POST(post({ "x-real-ip": "2001:db8::1" }));
    expect(seen[0]?.get("x-kyrbeis-client-ip")).toBe("2001:db8::1");
  });

  it("sends neither header without the key", async () => {
    const { fetchImpl, seen } = recorder();
    vi.stubGlobal("fetch", fetchImpl);
    await sandboxRoute.POST(post({ "x-forwarded-for": "203.0.113.7" }));
    expect(seen[0]?.has("x-kyrbeis-client-ip")).toBe(false);
    expect(seen[0]?.has("x-kyrbeis-proxy-key")).toBe(false);
  });

  it("sends neither header without a visitor address", async () => {
    vi.stubEnv("SANDBOX_PROXY_KEY", KEY);
    const { fetchImpl, seen } = recorder();
    vi.stubGlobal("fetch", fetchImpl);
    await sandboxRoute.POST(post());
    expect(seen[0]?.has("x-kyrbeis-client-ip")).toBe(false);
    expect(seen[0]?.has("x-kyrbeis-proxy-key")).toBe(false);
  });

  it.each([
    [200, '{"sandbox_ledger_id":"sb1"}'],
    [429, '{"error":"sandbox_rate_limited","message":"raw"}'],
    [500, "not json"],
  ])("never puts the key in a %i response", async (status, body) => {
    vi.stubEnv("SANDBOX_PROXY_KEY", KEY);
    vi.stubGlobal("fetch", recorder(() => new Response(body, { status })).fetchImpl);
    const res = await sandboxRoute.POST(post({ "x-forwarded-for": "203.0.113.7" }));
    const shown = `${await res.text()} ${JSON.stringify([...res.headers])}`;
    expect(shown).not.toContain(KEY);
  });
});
