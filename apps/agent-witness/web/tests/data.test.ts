// Tests for the Agent Witness web data layer (tasks 12.1; proves W9.1, W9.2, W9.3).
// No network: every request goes to a fake fetch defined in this file.
//
// Module interfaces these tests define (12.2 and 12.3 must implement them):
//   src/lib/client.ts     createClient(baseUrl: string, fetchImpl: typeof fetch): ApiClient
//                         (console-kit createApiClient; GET only, no Authorization header)
//   src/lib/config.ts     readConfig(env: Record<string, string | undefined>)
//                         -> { apiUrl: string; ledgerId: string }; reads only
//                         KYRBEIS_API_URL and AGENT_WITNESS_LEDGER_ID
//   src/lib/translate.ts  translateAction(data: unknown) -> { tool, path, at, status }
//                         translateSession(data: unknown) -> { state, startedAt, stoppedAt, actions: string[] }
//                         path is "redacted" when stored path is null; malformed data throws Error
//   src/lib/timeline.ts   loadTimeline(client: ApiClient)
//                         -> { sessions: Array<{ id, state, startedAt, stoppedAt,
//                              actions: Array<{ id, tool, path, at, status }> }> }
//                         unknown_document on the Index_Document gives { sessions: [] }
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { createClient } from "../src/lib/client.js";
import { readConfig } from "../src/lib/config.js";
import { translateAction, translateSession } from "../src/lib/translate.js";
import { loadTimeline } from "../src/lib/timeline.js";

const BASE = "https://api.example.test";
const L = "witness";
const INDEX = "00000000-0000-0000-0000-000000000001";
const docUrl = (table: string, id: string) => `${BASE}/ledgers/${L}/documents/${table}/${id}`;

interface Call {
  url: string;
  method: string | undefined;
  headers: Headers;
}

type Route = { status?: number; body: unknown };

/** Fake fetch: records every call and tracks the peak number of in-flight requests. */
function fakeFetch(routes: Record<string, Route>) {
  const calls: Call[] = [];
  let inFlight = 0;
  const stats = { peak: 0 };
  const fetchImpl = (async (input: unknown, init?: RequestInit) => {
    const url = String(input);
    calls.push({ url, method: init?.method, headers: new Headers(init?.headers) });
    inFlight += 1;
    stats.peak = Math.max(stats.peak, inFlight);
    await new Promise((r) => setTimeout(r, 5));
    inFlight -= 1;
    const route = routes[url];
    const status = route ? (route.status ?? 200) : 404;
    const body = route
      ? route.body
      : { error: "unknown_document", message: "no such document" };
    return new Response(JSON.stringify(body), { status });
  }) as typeof fetch;
  return { fetchImpl, calls, stats };
}

const revision = (data: unknown, version = 1) => ({ version, canonical: { data } });
const actionData = (n: number, path: string | null = `src/f${n}.rs`) => ({
  kind: "action",
  line_id: "a".repeat(64),
  tool: `tool${n}`,
  path,
  args_hash: "b".repeat(64),
  result_hash: "c".repeat(64),
  status: "recorded",
  at: "2026-01-01T00:00:00Z",
});
const sessionData = (actions: string[]) => ({
  kind: "session",
  state: "stopped",
  started_at: "2026-01-01T00:00:00Z",
  stopped_at: "2026-01-01T00:01:00Z",
  actions,
});

describe("web_sends_only_get_and_holds_no_token", () => {
  it("issues only GET requests and no Authorization header", async () => {
    const routes: Record<string, Route> = {
      [docUrl("sessions", INDEX)]: { body: revision({ kind: "index", sessions: ["s1"] }) },
      [docUrl("sessions", "s1")]: { body: revision(sessionData(["x1"])) },
      [docUrl("actions", "x1")]: { body: revision(actionData(1)) },
      [`${BASE}/ledgers/${L}/digests`]: { body: [] },
      [`${BASE}/health`]: { body: { status: "ok" } },
    };
    const { fetchImpl, calls } = fakeFetch(routes);
    const client = createClient(BASE, fetchImpl);
    await loadTimeline(client);
    await client.digests(L);
    await client.health();
    expect(calls.length).toBeGreaterThanOrEqual(5);
    for (const c of calls) {
      expect(c.method).toBe("GET");
      expect(c.headers.has("authorization")).toBe(false);
    }
  });

  it("config exposes only the API URL and ledger id", () => {
    const cfg = readConfig({ KYRBEIS_API_URL: BASE, AGENT_WITNESS_LEDGER_ID: L });
    expect(Object.keys(cfg).sort()).toEqual(["apiUrl", "ledgerId"]);
  });

  it("config never reads KYRBEIS_API_TOKEN", () => {
    const read: string[] = [];
    const base: Record<string, string> = {
      KYRBEIS_API_URL: BASE,
      AGENT_WITNESS_LEDGER_ID: L,
      KYRBEIS_API_TOKEN: "fake-value-not-a-secret",
    };
    const env = new Proxy(base, {
      get(target, key) {
        read.push(String(key));
        return target[key as string];
      },
      has(target, key) {
        read.push(String(key));
        return key in target;
      },
      ownKeys(target) {
        read.push("<enumerate>");
        return Reflect.ownKeys(target);
      },
    });
    const cfg = readConfig(env);
    expect(read).not.toContain("KYRBEIS_API_TOKEN");
    expect(read).not.toContain("<enumerate>");
    expect(JSON.stringify(cfg)).not.toContain("fake-value-not-a-secret");
  });

  it("web sources mention no API token", () => {
    for (const f of ["config", "client", "translate", "timeline"]) {
      const src = readFileSync(new URL(`../src/lib/${f}.ts`, import.meta.url), "utf8");
      expect(src).not.toMatch(/API_TOKEN/);
      expect(src).not.toMatch(/authorization/i);
      expect(src).not.toMatch(/\b(POST|PUT|PATCH|DELETE)\b/);
    }
  });
});

describe("translate", () => {
  it("turns action data into tool, path, at and status", () => {
    expect(translateAction(actionData(1))).toEqual({
      tool: "tool1",
      path: "src/f1.rs",
      at: "2026-01-01T00:00:00Z",
      status: "recorded",
    });
  });

  it("shows a null path as redacted", () => {
    expect(translateAction(actionData(2, null)).path).toBe("redacted");
  });

  it("preserves the stored action order in a session", () => {
    const ids = ["u3", "u1", "u2"];
    const s = translateSession(sessionData(ids));
    expect(s.actions).toEqual(ids);
    expect(s.state).toBe("stopped");
    expect(s.startedAt).toBe("2026-01-01T00:00:00Z");
    expect(s.stoppedAt).toBe("2026-01-01T00:01:00Z");
  });

  it("rejects malformed data with an error", () => {
    const badActions: unknown[] = [null, "text", 42, [], {}, { ...actionData(1), tool: 7 }];
    for (const bad of badActions) expect(() => translateAction(bad)).toThrow(Error);
    const badSessions: unknown[] = [null, {}, { ...sessionData([]), actions: "x" }, { ...sessionData([]), actions: [1] }];
    for (const bad of badSessions) expect(() => translateSession(bad)).toThrow(Error);
  });
});

describe("loadTimeline", () => {
  it("returns an empty result when the Index_Document is unknown", async () => {
    const { fetchImpl } = fakeFetch({});
    const result = await loadTimeline(createClient(BASE, fetchImpl));
    expect(result).toEqual({ sessions: [] });
  });

  it("reads at most 8 requests at once and keeps session and action order", async () => {
    const sessionIds = ["s1", "s2", "s3"];
    const routes: Record<string, Route> = {
      [docUrl("sessions", INDEX)]: { body: revision({ kind: "index", sessions: sessionIds }) },
    };
    const expected: string[][] = [];
    let n = 0;
    for (const sid of sessionIds) {
      // Reverse ids so stored order differs from any sorted order.
      const ids = Array.from({ length: 12 }, (_, i) => `${sid}-a${String(12 - i).padStart(2, "0")}`);
      expected.push(ids.map(() => `tool${++n}`));
      ids.forEach((id, i) => {
        routes[docUrl("actions", id)] = { body: revision(actionData(expected[expected.length - 1]![i]!.slice(4) as unknown as number)) };
      });
      routes[docUrl("sessions", sid)] = { body: revision(sessionData(ids)) };
    }
    const { fetchImpl, calls, stats } = fakeFetch(routes);
    const result = await loadTimeline(createClient(BASE, fetchImpl));
    expect(result.sessions.map((s) => s.id)).toEqual(sessionIds);
    expect(result.sessions.map((s) => s.actions.map((a) => a.tool))).toEqual(expected);
    expect(calls).toHaveLength(1 + 3 + 36);
    expect(stats.peak).toBeGreaterThan(1);
    expect(stats.peak).toBeLessThanOrEqual(8);
  });
});
