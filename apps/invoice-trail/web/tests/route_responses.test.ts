// Pins the exact status, content type and body text of the app routes' error answers.
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as bundleRoute from "../src/app/api/bundle/[id]/route.js";
import * as proofRoute from "../src/app/api/proof/route.js";

beforeEach(() => {
  vi.stubEnv("KYRBEIS_API_URL", "https://api.example.test");
  vi.stubEnv("INVOICE_TRAIL_LEDGER_ID", "invoices");
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

function upstream(answer: () => Response) {
  vi.stubGlobal("fetch", async () => answer());
}
const down = () => {
  throw new TypeError("fetch failed");
};
const reply = (status: number, body: string) => () => new Response(body, { status });
const get = (path: string) => new Request(`http://localhost${path}`);
const bundle = () =>
  bundleRoute.GET(get("/api/bundle/x"), { params: Promise.resolve({ id: "x" }) });

async function seen(res: Response) {
  return { status: res.status, type: res.headers.get("content-type"), text: await res.text() };
}
const json = (status: number, text: string) => ({ status, type: "application/json", text });
const NETWORK = json(
  502,
  `{"error":"network","message":"The night crew can't reach the ledger right now. Try again in a minute."}`,
);

describe("GET /api/proof errors", () => {
  it("answers 400 with the reason", async () => {
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=x&digest=d")))).toEqual(
      json(400, '{"error":"bad_request","message":"seq must be a whole number"}'),
    );
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=1")))).toEqual(
      json(400, '{"error":"bad_request","message":"digest is required"}'),
    );
  });
  it("answers 502 when the ledger is down or answers non-JSON", async () => {
    upstream(down);
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=1&digest=d")))).toEqual(NETWORK);
    upstream(reply(500, "<html>"));
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=1&digest=d")))).toEqual(NETWORK);
  });
  it("answers 404 on an unknown digest and 502 on another upstream code", async () => {
    upstream(reply(404, '{"error":"unknown_digest","message":"none"}'));
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=1&digest=d")))).toEqual(
      json(404, '{"error":"unknown_digest","message":"none"}'),
    );
    upstream(reply(400, '{"error":"bad_seq","message":"m"}'));
    expect(await seen(await proofRoute.GET(get("/api/proof?seq=1&digest=d")))).toEqual(
      json(502, '{"error":"bad_seq","message":"m"}'),
    );
  });
});

describe("GET /api/bundle/[id] errors", () => {
  it("answers 404 on an unknown invoice", async () => {
    upstream(reply(404, '{"error":"unknown_document","message":"none"}'));
    expect(await seen(await bundle())).toEqual(
      json(404, '{"error":"unknown_document","message":"none"}'),
    );
  });
  it("answers 502 when the ledger is down", async () => {
    upstream(down);
    expect(await seen(await bundle())).toEqual(NETWORK);
  });
});
