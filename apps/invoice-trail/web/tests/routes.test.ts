// Route tests for the app's own API routes (task 15.1; proves I9.4, I10.1, I14.3).
// No network: the global fetch is replaced by the fake fetch in tests/helpers.ts.
//
// Route API these tests assume (task 15.3 must implement it):
//   src/app/api/proof/route.ts
//     export async function GET(request: Request): Promise<Response>
//     Reads ?seq and ?digest, makes ONE upstream GET inclusionProof(ledger, seq, digest)
//     with ledger and API URL from readConfig(process.env), and answers the InclusionJson
//     as JSON. A missing or non-numeric seq or a missing digest answers 400 with no
//     upstream request. An upstream ApiError answers a non-2xx JSON { error, message }.
//   src/app/api/bundle/[id]/route.ts
//     export async function GET(request: Request, ctx: { params: Promise<{ id: string }> }): Promise<Response>
//     Makes 3 + N upstream GET requests (history, digests, N inclusion proofs, anchor) and
//     answers assembleBundle(...) as JSON (format "invoice-trail-bundle").
//   Neither module exports POST, PUT, PATCH or DELETE; neither sends an Authorization
//   header or reads a token.
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as bundleRoute from "../src/app/api/bundle/[id]/route.js";
import * as proofRoute from "../src/app/api/proof/route.js";
import {
  BASE,
  caRoutes,
  DOC,
  fakeFetch,
  inclusionFor,
  inclusionUrl,
  invoiceHistory,
  L,
} from "./helpers.js";

beforeEach(() => {
  vi.stubEnv("KYRBEIS_API_URL", BASE);
  vi.stubEnv("INVOICE_TRAIL_LEDGER_ID", L);
});
afterEach(() => {
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
});

function upstream(routes = caRoutes(3)) {
  const fake = fakeFetch(routes);
  vi.stubGlobal("fetch", fake.fetchImpl);
  return fake.calls;
}
const bundleLastSeq = async (n: number) => invoiceHistory(n)[n - 1]?.seq;
const get = (path: string) => new Request(`http://localhost${path}`, { method: "GET" });

describe("routes_issue_get_only_and_no_token", () => {
  it("exports only GET from both route modules", () => {
    for (const mod of [proofRoute, bundleRoute]) {
      expect(typeof mod.GET).toBe("function");
      for (const verb of ["POST", "PUT", "PATCH", "DELETE"]) {
        expect(verb in mod, verb).toBe(false);
      }
    }
  });

  it("the route sources hold no token or write verb", () => {
    for (const rel of ["../src/app/api/proof/route.ts", "../src/app/api/bundle/[id]/route.ts"]) {
      const src = readFileSync(new URL(rel, import.meta.url), "utf8");
      expect(src, rel).not.toMatch(/authorization|bearer|token/i);
      expect(src, rel).not.toMatch(/method:\s*["'](?!GET)/);
    }
  });

  it("the proof route makes one upstream GET with no Authorization header", async () => {
    const calls = upstream();
    const res = await proofRoute.GET(get("/api/proof?seq=2&digest=dg-1"));
    expect(res.status).toBe(200);
    expect(await res.json()).toEqual(inclusionFor(2));
    expect(calls).toHaveLength(1);
    expect(calls[0]?.url).toBe(inclusionUrl(2, "dg-1"));
    expect(calls[0]?.method).toBe("GET");
    expect(calls[0]?.headers.has("authorization")).toBe(false);
  });

  it("the proof route answers 400 without an upstream request on bad input", async () => {
    const calls = upstream();
    for (const q of ["", "?seq=x&digest=dg-1", "?seq=2", "?digest=dg-1"]) {
      const res = await proofRoute.GET(get(`/api/proof${q}`));
      expect(res.status, q).toBe(400);
    }
    expect(calls).toHaveLength(0);
  });

  it("the bundle route makes 3 + N upstream GETs, none with a token, and returns the bundle", async () => {
    const n = 3;
    const calls = upstream(caRoutes(n));
    const res = await bundleRoute.GET(get(`/api/bundle/${DOC}`), {
      params: Promise.resolve({ id: DOC }),
    });
    expect(res.status).toBe(200);
    expect(calls).toHaveLength(3 + n);
    expect(calls.every((c) => c.method === "GET")).toBe(true);
    expect(calls.every((c) => !c.headers.has("authorization"))).toBe(true);
    const bundle = (await res.json()) as {
      format: string;
      revisions: unknown[];
      ledger_id: string;
      newest_version: unknown;
      newest_seq: unknown;
    };
    // proves H2.1: the claim names the last revision of the list
    expect(bundle.newest_version).toBe(n - 1);
    expect(bundle.newest_seq).toBe(await bundleLastSeq(n));
    expect(bundle.format).toBe("invoice-trail-bundle");
    expect(bundle.revisions).toHaveLength(n);
    expect(bundle.ledger_id).toBe(L);
  });
});
