// proves D9.3, D9.4
// Query validation and handlers of the three route handlers, run against a real
// client over a fake fetch. No Next runtime is needed: the handlers are pure.

import { ApiError, createApiClient, FIXED_ERROR } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import {
  handleAction,
  handleActions,
  handleSessions,
  parseId,
  parseOffset,
} from "../src/lib/routes.js";
import { fetchAction, fetchActions, fetchSessions } from "../src/lib/webFetch.js";

const BASE = "https://api.example.test";
const L = "witness";
const INDEX = "00000000-0000-0000-0000-000000000001";
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });

const IDS = Array.from({ length: 12 }, (_, i) => `s${String(i + 1).padStart(2, "0")}`);

function client() {
  const urls: string[] = [];
  const fetchImpl = (async (input: unknown) => {
    const path = String(input).slice(BASE.length);
    urls.push(path);
    if (path === `/ledgers/${L}/documents/sessions/${INDEX}`) {
      return json({ seq: 0, canonical: { data: { sessions: IDS } } });
    }
    let m = path.match(/^\/ledgers\/witness\/documents\/sessions\/(s\d+)$/);
    if (m) {
      const acts = [`${m[1]}-a0`, `${m[1]}-a1`, `${m[1]}-a2`];
      return json({
        seq: 1,
        canonical: {
          data: { state: "stopped", started_at: "t0", stopped_at: "t1", actions: acts },
        },
      });
    }
    m = path.match(/^\/ledgers\/witness\/documents\/actions\/(.+)$/);
    if (m) {
      return json({
        seq: 2,
        canonical: { data: { tool: "write", path: "a.rs", at: "t", status: "ok" } },
      });
    }
    if (path === `/ledgers/${L}/digests`) return json([]);
    return json({ error: "unknown_document", message: "none" }, 404);
  }) as typeof fetch;
  return { api: createApiClient(BASE, fetchImpl), urls };
}

describe("parseOffset", () => {
  it("accepts a missing offset as 0 and plain non-negative integers", () => {
    expect(parseOffset(null)).toBe(0);
    expect(parseOffset("0")).toBe(0);
    expect(parseOffset("50")).toBe(50);
  });
  it("rejects negative, fractional, huge, signed and non-numeric text", () => {
    for (const bad of ["-1", "1.5", "abc", "", " 5", "+5", "1e3", "9999999999"]) {
      expect(parseOffset(bad)).toBeNull();
    }
  });
});

describe("parseId", () => {
  it("accepts short safe ids and rejects empty, long and odd ones", () => {
    expect(parseId("s01")).toBe("s01");
    expect(parseId("3f2a-9b")).toBe("3f2a-9b");
    for (const bad of [null, "", "a/b", "a b", "..", "x".repeat(65), "a?b"]) {
      expect(parseId(bad)).toBeNull();
    }
  });
});

describe("handlers", () => {
  it("/api/actions answers 400 with a short error for bad input and makes no request", async () => {
    const { api, urls } = client();
    for (const q of ["", "session=a/b", "session=s01&offset=-1", "session=s01&offset=x"]) {
      const r = await handleActions(api, L, new URLSearchParams(q));
      expect(r.status).toBe(400);
      expect(r.body).toEqual({ error: "bad_request", message: "Bad query." });
    }
    expect(urls).toEqual([]);
  });

  it("/api/actions returns the page of the session's actions from the offset", async () => {
    const { api } = client();
    const r = await handleActions(api, L, new URLSearchParams("session=s05&offset=1"));
    expect(r.status).toBe(200);
    const body = r.body as { actions: { id: string }[]; nextOffset: number | null };
    expect(body.actions.map((a) => a.id)).toEqual(["s05-a1", "s05-a2"]);
    expect(body.nextOffset).toBeNull();
  });

  it("/api/sessions answers 400 for a bad offset", async () => {
    const { api } = client();
    expect((await handleSessions(api, L, new URLSearchParams("offset=-3"))).status).toBe(400);
    expect((await handleSessions(api, L, new URLSearchParams(""))).status).toBe(400);
  });

  it("/api/sessions returns the 10 sessions before the offset, newest first", async () => {
    const { api } = client();
    const r = await handleSessions(api, L, new URLSearchParams("offset=12"));
    expect(r.status).toBe(200);
    const body = r.body as { chips: { id: string }[]; olderIds: string[] };
    expect(body.chips.map((c) => c.id)).toEqual(IDS.slice(2).reverse());
    expect(body.olderIds).toEqual(["s01", "s02"]);
  });

  it("/api/action answers 400 for a missing or bad id and makes no request", async () => {
    const { api, urls } = client();
    expect((await handleAction(api, L, new URLSearchParams(""))).status).toBe(400);
    expect((await handleAction(api, L, new URLSearchParams("id=a/b"))).status).toBe(400);
    expect(urls).toEqual([]);
  });

  it("/api/action returns the loader result for a good id", async () => {
    const calls: string[] = [];
    const { api } = client();
    const fake = {
      ...api,
      history: async (...a: unknown[]) => {
        calls.push(String(a[2]));
        return [{ seq: 7 }];
      },
      digests: async () => [],
    };
    const r = await handleAction(fake as never, L, new URLSearchParams("id=act-1"));
    expect(r.status).toBe(200);
    expect((r.body as { revision: { seq: number } }).revision.seq).toBe(7);
    expect(calls).toEqual(["act-1"]);
  });

  it("an API error keeps its code and message in { error, message }", async () => {
    const { api } = client();
    const missing = {
      ...api,
      history: async () => {
        throw new ApiError("unknown_document", "No such document.");
      },
    };
    const r = await handleAction(missing as never, L, new URLSearchParams("id=act-1"));
    expect(r).toEqual({
      status: 404,
      body: { error: "unknown_document", message: "No such document." },
    });
  });

  it("malformed upstream data is a 502 with the malformed code", async () => {
    const { api } = client();
    const odd = { ...api, history: async () => [], digests: async () => [] };
    const r = await handleAction(odd as never, L, new URLSearchParams("id=act-1"));
    expect(r.status).toBe(502);
    expect((r.body as { error: string }).error).toBe("malformed");
  });

  it("an unexpected failure gives a fixed text, not the raw message", async () => {
    const { api } = client();
    const broken = {
      ...api,
      history: async () => {
        throw new Error("secret detail");
      },
    };
    const r = await handleAction(broken as never, L, new URLSearchParams("id=act-1"));
    expect(r.status).toBe(500);
    expect(r.body).toEqual({
      error: "internal",
      message: "Something went wrong on the server. Reload to try again.",
    });
  });
});

describe("webFetch", () => {
  const ok = (body: unknown) => (async () => json(body)) as unknown as typeof fetch;
  const url = (calls: string[]) =>
    (async (u: unknown) => {
      calls.push(String(u));
      return json({ actions: [], nextOffset: null });
    }) as unknown as typeof fetch;

  it("calls the app's own routes with encoded queries", async () => {
    const calls: string[] = [];
    await fetchActions("s 1", 50, url(calls));
    await fetchSessions(20, url(calls));
    await fetchAction("a&b", url(calls));
    expect(calls).toEqual([
      "/witness/api/actions?session=s%201&offset=50",
      "/witness/api/sessions?offset=20",
      "/witness/api/action?id=a%26b",
    ]);
  });

  it("returns the parsed body on success", async () => {
    expect(await fetchActions("s", 0, ok({ actions: [], nextOffset: null }))).toEqual({
      actions: [],
      nextOffset: null,
    });
  });

  it("throws the fixed error on a non-200 answer or a network failure", async () => {
    const bad = (async () => json({ error: "x" }, 400)) as unknown as typeof fetch;
    const down = (async () => {
      throw new Error("boom");
    }) as unknown as typeof fetch;
    await expect(fetchAction("a", bad)).rejects.toBe(FIXED_ERROR);
    await expect(fetchSessions(0, down)).rejects.toBe(FIXED_ERROR);
  });
});
