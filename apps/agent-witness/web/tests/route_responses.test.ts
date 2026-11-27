// Pins the exact status, content type and body text of every app route answer.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as actionRoute from "../src/app/api/action/route.js";
import * as actionsRoute from "../src/app/api/actions/route.js";
import * as sandboxIdRoute from "../src/app/api/sandbox/[id]/route.js";
import * as sandboxRoute from "../src/app/api/sandbox/route.js";
import * as sessionsRoute from "../src/app/api/sessions/route.js";

const BASE = "https://api.example.test";

beforeEach(() => {
  vi.stubEnv("KYRBEIS_API_URL", BASE);
  vi.stubEnv("AGENT_WITNESS_LEDGER_ID", "witness");
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

function upstream(answer: () => Response | Promise<Response>) {
  vi.stubGlobal("fetch", async () => answer());
}
const down = () => {
  throw new TypeError("fetch failed");
};
const reply = (status: number, body: string) => () => new Response(body, { status });
const get = (path: string) => new Request(`http://localhost${path}`);
const post = () => new Request("http://localhost/api/sandbox", { method: "POST" });
const ctx = (id: string) => ({ params: Promise.resolve({ id }) });

async function seen(res: Response) {
  return { status: res.status, type: res.headers.get("content-type"), text: await res.text() };
}

const BAD = {
  status: 400,
  type: "application/json",
  text: '{"error":"bad_request","message":"Bad query."}',
};
const NETWORK = {
  status: 502,
  type: "application/json",
  text: `{"error":"network","message":"The night crew can't reach the ledger right now. Try again in a minute."}`,
};
const UNKNOWN = {
  status: 404,
  type: "application/json",
  text: '{"error":"unknown_document","message":"none"}',
};
const unknown = reply(404, '{"error":"unknown_document","message":"none"}');

describe("GET /api/actions", () => {
  it("answers 400 on a bad query", async () => {
    expect(await seen(await actionsRoute.GET(get("/api/actions?session=a b")))).toEqual(BAD);
  });
  it("answers 502 when the ledger is down", async () => {
    upstream(down);
    expect(await seen(await actionsRoute.GET(get("/api/actions?session=s1")))).toEqual(NETWORK);
  });
  it("answers 502 on a non-JSON upstream body", async () => {
    upstream(reply(500, "<html>"));
    expect(await seen(await actionsRoute.GET(get("/api/actions?session=s1")))).toEqual(NETWORK);
  });
  it("answers 404 on an unknown document", async () => {
    upstream(unknown);
    expect(await seen(await actionsRoute.GET(get("/api/actions?session=s1")))).toEqual(UNKNOWN);
  });
});

describe("GET /api/sessions", () => {
  it("answers 400 without an offset", async () => {
    expect(await seen(await sessionsRoute.GET(get("/api/sessions")))).toEqual(BAD);
  });
  it("answers 502 when the ledger is down", async () => {
    upstream(down);
    expect(await seen(await sessionsRoute.GET(get("/api/sessions?offset=0")))).toEqual(NETWORK);
  });
  it("answers 502 on an upstream 5xx error body", async () => {
    upstream(reply(503, '{"error":"busy","message":"later"}'));
    expect(await seen(await sessionsRoute.GET(get("/api/sessions?offset=0")))).toEqual({
      status: 502,
      type: "application/json",
      text: '{"error":"busy","message":"later"}',
    });
  });
});

describe("GET /api/action", () => {
  it("answers 400 on a bad id", async () => {
    expect(await seen(await actionRoute.GET(get("/api/action?id=..")))).toEqual(BAD);
  });
  it("answers 404 on an unknown action", async () => {
    upstream(unknown);
    expect(await seen(await actionRoute.GET(get("/api/action?id=a1")))).toEqual(UNKNOWN);
  });
  it("answers 502 when the ledger is down", async () => {
    upstream(down);
    expect(await seen(await actionRoute.GET(get("/api/action?id=a1")))).toEqual(NETWORK);
  });
});

describe("POST /api/sandbox", () => {
  it("answers 200 with only the id", async () => {
    upstream(reply(200, '{"sandbox_ledger_id":"sb1","extra":"x"}'));
    expect(await seen(await sandboxRoute.POST(post()))).toEqual({
      status: 200,
      type: "application/json",
      text: '{"id":"sb1"}',
    });
  });
  it("answers 429 when rate limited", async () => {
    upstream(reply(429, '{"error":"sandbox_rate_limited","message":"raw"}'));
    expect(await seen(await sandboxRoute.POST(post()))).toEqual({
      status: 429,
      type: "application/json",
      text: `{"error":"sandbox_rate_limited","message":"You've made a lot of sandboxes this hour. Try again a little later."}`,
    });
  });
  it("answers 503 when switched off", async () => {
    upstream(reply(503, '{"error":"sandbox_disabled"}'));
    expect(await seen(await sandboxRoute.POST(post()))).toEqual({
      status: 503,
      type: "application/json",
      text: '{"error":"sandbox_disabled","message":"The sandbox is closed for now. The rest of the site still works."}',
    });
  });
  it("answers 502 when the ledger is down or the body is not JSON", async () => {
    upstream(down);
    expect(await seen(await sandboxRoute.POST(post()))).toEqual(NETWORK);
    upstream(reply(200, "nope"));
    expect(await seen(await sandboxRoute.POST(post()))).toEqual(NETWORK);
  });
  it("answers 502 on another upstream 4xx code", async () => {
    upstream(reply(418, '{"error":"teapot","message":"raw"}'));
    expect(await seen(await sandboxRoute.POST(post()))).toEqual({
      status: 502,
      type: "application/json",
      text: `{"error":"teapot","message":"The night crew can't reach the ledger right now. Try again in a minute."}`,
    });
  });
});

describe("GET /api/sandbox/[id]", () => {
  it("answers 400 on a bad id", async () => {
    expect(await seen(await sandboxIdRoute.GET(get("/api/sandbox/x"), ctx("a/b")))).toEqual(BAD);
  });
  it("answers 404 on an unknown sandbox", async () => {
    upstream(unknown);
    expect(await seen(await sandboxIdRoute.GET(get("/api/sandbox/x"), ctx("sb1")))).toEqual(
      UNKNOWN,
    );
  });
  it("answers 502 when the ledger is down", async () => {
    upstream(down);
    expect(await seen(await sandboxIdRoute.GET(get("/api/sandbox/x"), ctx("sb1")))).toEqual(
      NETWORK,
    );
  });
});
