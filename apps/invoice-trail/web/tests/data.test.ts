// Tests for the Invoice Trail web data layer (task 14.1; proves I9.3, I14.1, I14.4, I15.6, I6.6).
// No network: every request goes to the fake fetch in tests/helpers.ts.
// formatInr and Property 9 live in tests/inr.test.ts.
//
// Module interfaces these tests define (14.2 must implement them):
//   src/lib/config.ts    readConfig(env: Record<string, string | undefined>)
//                        -> { apiUrl: string; ledgerId: string }; reads only
//                        KYRBEIS_API_URL and INVOICE_TRAIL_LEDGER_ID
//   src/lib/client.ts    createClient(baseUrl: string, fetchImpl: typeof fetch): ApiClient
//                        (console-kit createApiClient; GET only, no Authorization header)
//   src/lib/index-id.ts  indexId(fy: number): Promise<string>   (Web Crypto, "index|<fy>")
//   src/lib/inr.ts       formatInr(paisa: string): string       (BigInt/string math only)
//   src/lib/diff.ts      changedFields(a, b): string[]  top-level keys whose values differ, sorted
//   src/lib/translate.ts toInvoiceRows(indexDoc: RevisionJson): InvoiceRow[]
//                          InvoiceRow = { invoiceId, number, date, buyer, total, status, kind }
//                          sorted once by date then number; malformed data throws Error
//                        loadInvoiceRows(client, ledgerId, fy): Promise<InvoiceRow[]>
//                          one document() request; unknown_document (404) gives []
//                        toInvoiceView(history: RevisionJson[]): InvoiceView
//                          InvoiceView = { number, status, current: data of the newest revision,
//                            revisions: Array<{ seq, version, actor, reason, at, data }> in stored order }
//                          empty history throws Error
import { readFileSync } from "node:fs";
import { ApiError, type RevisionJson } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { createClient } from "../src/lib/client.js";
import { readConfig } from "../src/lib/config.js";
import { changedFields } from "../src/lib/diff.js";
import { indexId } from "../src/lib/index-id.js";
import { loadInvoiceRows, toInvoiceRows, toInvoiceView } from "../src/lib/translate.js";
import { BASE, docUrl, entry, fakeFetch, indexDoc, L, rev } from "./helpers.js";
import { must } from "./must.js";

const idsFile = JSON.parse(
  readFileSync(new URL("../../verifier/fixtures/ids.json", import.meta.url), "utf8"),
) as { indexes: Array<{ fy: number; uuid: string }> };

describe("web_sends_only_get_and_holds_no_token", () => {
  it("issues only GET requests and no Authorization header", async () => {
    const id = await indexId(2025);
    const { fetchImpl, calls } = fakeFetch({
      [docUrl("index", id)]: { body: indexDoc([entry("A1", "2026-04-01", "100")]) },
      [docUrl("invoices", "d")]: { body: rev(1, 0, { number: "A1", status: "issued" }) },
      [`${docUrl("invoices", "d")}/history`]: {
        body: [rev(1, 0, { number: "A1", status: "issued" })],
      },
      [`${BASE}/ledgers/${L}/digests`]: { body: [] },
      [`${BASE}/health`]: { body: { status: "ok" } },
    });
    const client = createClient(BASE, fetchImpl);
    await loadInvoiceRows(client, L, 2025);
    await client.history(L, "invoices", "d");
    await client.digests(L);
    await client.health();
    expect(calls.length).toBe(4);
    for (const c of calls) {
      expect(c.method).toBe("GET");
      expect(c.headers.has("authorization")).toBe(false);
    }
  });

  it("config exposes only the API URL and ledger id and never reads the token", () => {
    // Built at run time so the repository holds no token-looking value.
    const token = "t".repeat(24);
    const read: string[] = [];
    const base: Record<string, string> = {
      KYRBEIS_API_URL: BASE,
      INVOICE_TRAIL_LEDGER_ID: L,
      KYRBEIS_API_TOKEN: token,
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
    expect(Object.keys(cfg).sort()).toEqual(["apiUrl", "ledgerId"]);
    expect(read).not.toContain("KYRBEIS_API_TOKEN");
    expect(read).not.toContain("<enumerate>");
    expect(JSON.stringify(cfg)).not.toContain(token);
  });

  it("web sources mention no API token, no write method and no float parsing", () => {
    for (const f of ["config", "client", "translate", "index-id", "inr", "diff", "bundle"]) {
      const src = readFileSync(new URL(`../src/lib/${f}.ts`, import.meta.url), "utf8");
      expect(src).not.toMatch(/API_TOKEN/);
      expect(src).not.toMatch(/authorization/i);
      expect(src).not.toMatch(/\b(POST|PUT|PATCH|DELETE)\b/);
      expect(src).not.toMatch(/parseFloat|toFixed|Number\(/);
    }
  });
});

describe("indexId", () => {
  it("matches every vector in ids.json", async () => {
    expect(idsFile.indexes.length).toBeGreaterThan(0);
    for (const v of idsFile.indexes) expect(await indexId(v.fy)).toBe(v.uuid);
  });

  it("is a lowercase hyphenated uuid", async () => {
    expect(await indexId(2030)).toMatch(
      /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/,
    );
  });
});

describe("translate", () => {
  it("turns the index document into rows sorted by date then number", () => {
    const rows = toInvoiceRows(
      indexDoc([
        entry("B2", "2026-05-01", "200"),
        entry("A2", "2026-04-01", "300"),
        entry("A1", "2026-04-01", "100"),
      ]),
    );
    expect(rows.map((r) => r.number)).toEqual(["A1", "A2", "B2"]);
    expect(rows[0]).toEqual({
      invoiceId: "id-A1",
      number: "A1",
      date: "2026-04-01",
      buyer: "Buyer A1",
      total: "100",
      status: "issued",
      kind: "invoice",
    });
  });

  it("loadInvoiceRows reads the index with one request and maps 404 to empty", async () => {
    const { fetchImpl, calls } = fakeFetch({});
    const rows = await loadInvoiceRows(createClient(BASE, fetchImpl), L, 2025);
    expect(rows).toEqual([]);
    expect(calls).toHaveLength(1);
    expect(must(calls[0]).url).toBe(docUrl("index", await indexId(2025)));
  });

  it("loadInvoiceRows returns the rows of an existing index with one request", async () => {
    const id = await indexId(2025);
    const { fetchImpl, calls } = fakeFetch({
      [docUrl("index", id)]: { body: indexDoc([entry("A1", "2026-04-01", "100")]) },
    });
    const rows = await loadInvoiceRows(createClient(BASE, fetchImpl), L, 2025);
    expect(rows.map((r) => r.number)).toEqual(["A1"]);
    expect(calls).toHaveLength(1);
  });

  it("loadInvoiceRows rethrows errors other than unknown_document", async () => {
    const id = await indexId(2025);
    const { fetchImpl } = fakeFetch({
      [docUrl("index", id)]: { status: 500, body: { error: "internal", message: "boom" } },
    });
    await expect(loadInvoiceRows(createClient(BASE, fetchImpl), L, 2025)).rejects.toMatchObject({
      code: "internal",
    });
  });

  it("builds an invoice view from the history in stored order", () => {
    const v0 = { number: "A1", status: "issued", totals: { total: "100" } };
    const v1 = { number: "A1", status: "issued", totals: { total: "250" } };
    const v2 = { number: "A1", status: "cancelled", totals: { total: "250" } };
    const view = toInvoiceView([
      rev(1, 0, v0, { actor: "invoice-trail", reason: null, at: "2026-04-01T00:00:00Z" }),
      rev(5, 1, v1, { actor: "ca", reason: "fix amount", at: "2026-04-02T00:00:00Z" }),
      rev(9, 2, v2, { actor: "ca", reason: "duplicate", at: "2026-04-03T00:00:00Z" }),
    ]);
    expect(view.number).toBe("A1");
    expect(view.status).toBe("cancelled");
    expect(view.current).toEqual(v2);
    expect(view.revisions.map((r) => [r.seq, r.version, r.actor, r.reason, r.at])).toEqual([
      [1, 0, "invoice-trail", null, "2026-04-01T00:00:00Z"],
      [5, 1, "ca", "fix amount", "2026-04-02T00:00:00Z"],
      [9, 2, "ca", "duplicate", "2026-04-03T00:00:00Z"],
    ]);
    expect(must(view.revisions[1]).data).toEqual(v1);
  });

  it("rejects malformed data with the malformed ApiError", () => {
    const malformed = (f: () => unknown) => {
      try {
        f();
      } catch (e) {
        return e instanceof ApiError && e.code === "malformed";
      }
      return false;
    };
    for (const bad of [
      null,
      {},
      { kind: "index" },
      { entries: "x" },
      { entries: [{ number: 7 }] },
      { kind: "index", entries: [entry("INV-1", "2025-05-01", "abc")] },
      { kind: "index", entries: [entry("INV-1", "2025-05-01", "1.50")] },
    ]) {
      const doc = { ...rev(1, 0, null), canonical: { data: bad } } as RevisionJson;
      expect(
        malformed(() => toInvoiceRows(doc)),
        JSON.stringify(bad),
      ).toBe(true);
    }
    expect(malformed(() => toInvoiceView([]))).toBe(true);
  });
});

describe("changedFields", () => {
  it("names the top-level fields whose values differ", () => {
    const a = { number: "A1", date: "2026-04-01", totals: { total: "100" }, status: "issued" };
    const b = { ...a, totals: { total: "250" }, status: "cancelled" };
    expect(changedFields(a, b)).toEqual(["status", "totals"]);
    expect(changedFields(a, a)).toEqual([]);
  });
});
