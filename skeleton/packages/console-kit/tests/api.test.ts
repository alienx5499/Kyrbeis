import { describe, expect, it } from "vitest";
import { type ApiClient, ApiError, createApiClient, FIXED_ERROR } from "../src/api.js";
import { type FakeRoutes, fakeFetch } from "./support/fakeFetch.js";

const BASE = "https://api.example.test";
const L = "acme";

type Call = (c: ApiClient) => Promise<unknown>;

// Eight method-to-URL pairs, checked against skeleton/crates/kyrbeis-api/src/routes/table.rs.
const PAIRS: ReadonlyArray<readonly [string, Call, string]> = [
  ["document", (c) => c.document(L, "invoices", "inv-1"), `/ledgers/${L}/documents/invoices/inv-1`],
  [
    "history",
    (c) => c.history(L, "invoices", "inv-1"),
    `/ledgers/${L}/documents/invoices/inv-1/history`,
  ],
  ["digests", (c) => c.digests(L), `/ledgers/${L}/digests`],
  [
    "inclusionProof",
    (c) => c.inclusionProof(L, 7, "d1"),
    `/ledgers/${L}/proofs/inclusion?seq=7&digest=d1`,
  ],
  [
    "consistencyProof",
    (c) => c.consistencyProof(L, "d1", "d2"),
    `/ledgers/${L}/proofs/consistency?from=d1&to=d2`,
  ],
  ["anchor", (c) => c.anchor(L, "d1"), `/ledgers/${L}/anchors/d1`],
  ["verify", (c) => c.verify(L), `/ledgers/${L}/verify`],
  ["health", (c) => c.health(), `/health`],
];

function okRoutes(): FakeRoutes {
  return Object.fromEntries(PAIRS.map(([, , path]) => [BASE + path, { body: {} }]));
}

describe("api client", () => {
  it.each(PAIRS)("%s calls the documented GET URL", async (_name, call, path) => {
    const { fetch, calls } = fakeFetch(okRoutes());
    await call(createApiClient(BASE, fetch));
    expect(calls).toHaveLength(1);
    expect(calls[0]?.url).toBe(BASE + path);
    expect(calls[0]?.init?.method).toBe("GET");
  });

  it("encodes path segments and query values", async () => {
    const url = `${BASE}/ledgers/a%2Fb/documents/t%20x/i%3Fd`;
    const { fetch, calls } = fakeFetch({ [url]: { body: {} } });
    await createApiClient(BASE, fetch).document("a/b", "t x", "i?d");
    expect(calls[0]?.url).toBe(url);
  });

  it("returns the parsed body on success", async () => {
    const { fetch } = fakeFetch({ [`${BASE}/health`]: { body: { status: "ok" } } });
    expect(await createApiClient(BASE, fetch).health()).toEqual({ status: "ok" });
  });

  it("api_client_maps_error_body", async () => {
    const { fetch } = fakeFetch({
      [`${BASE}/ledgers/${L}/verify`]: {
        status: 404,
        body: { error: "not_found", message: "No such ledger.", extra: "secret-detail" },
      },
    });
    const err = await createApiClient(BASE, fetch)
      .verify(L)
      .catch((e: unknown) => e);
    expect(err).toBeInstanceOf(ApiError);
    const api = err as ApiError;
    expect(api.code).toBe("not_found");
    expect(api.message).toBe("No such ledger.");
    expect(Object.keys(api).sort()).toEqual(["code", "message"]);
  });

  it("api_client_maps_error_body: network reject gives FIXED_ERROR", async () => {
    const { fetch } = fakeFetch({ [`${BASE}/health`]: { reject: true } });
    await expect(createApiClient(BASE, fetch).health()).rejects.toBe(FIXED_ERROR);
  });

  it("api_client_maps_error_body: non-JSON error body gives FIXED_ERROR", async () => {
    const { fetch } = fakeFetch({
      [`${BASE}/health`]: { status: 502, raw: "<html>Bad gateway</html>" },
    });
    await expect(createApiClient(BASE, fetch).health()).rejects.toBe(FIXED_ERROR);
  });

  it.each([
    ["non-string error", { error: 5, message: "x" }],
    ["missing message", { error: "bad" }],
    ["array body", ["error", "message"]],
    ["null body", null],
  ])("api_client_maps_error_body: odd error shape (%s) gives FIXED_ERROR", async (_n, body) => {
    const { fetch } = fakeFetch({ [`${BASE}/health`]: { status: 500, body } });
    await expect(createApiClient(BASE, fetch).health()).rejects.toBe(FIXED_ERROR);
  });

  it("api_client_never_sends_authorization", async () => {
    const { fetch, calls } = fakeFetch(okRoutes());
    const client = createApiClient(BASE, fetch);
    for (const [, call] of PAIRS) await call(client);
    expect(calls).toHaveLength(PAIRS.length);
    for (const { init } of calls) {
      expect(init?.method).toBe("GET");
      const headers = new Headers(init?.headers);
      expect(headers.has("authorization")).toBe(false);
      expect(headers.has("Authorization")).toBe(false);
      expect(headers.has("AUTHORIZATION")).toBe(false);
      for (const key of Object.keys(init ?? {}))
        expect(key.toLowerCase()).not.toBe("authorization");
    }
  });
});
