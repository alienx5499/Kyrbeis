// Shared test helpers for the Invoice Trail web data layer tests (task 14.1).
// No network: every request goes to the fake fetch defined here.
import type { RevisionJson } from "@kyrbeis/console-kit";

export const BASE = "https://api.example.test";
export const L = "ledger-1";

export interface Call {
  url: string;
  method: string | undefined;
  headers: Headers;
}
export type Route = { status?: number; body: unknown };

/** Fake fetch: records every call; unknown routes answer 404 unknown_document. */
export function fakeFetch(routes: Record<string, Route>) {
  const calls: Call[] = [];
  const fetchImpl = (async (input: unknown, init?: RequestInit) => {
    const url = String(input);
    calls.push({ url, method: init?.method, headers: new Headers(init?.headers) });
    const route = routes[url];
    const status = route ? (route.status ?? 200) : 404;
    const body = route ? route.body : { error: "unknown_document", message: "no such document" };
    return new Response(JSON.stringify(body), { status });
  }) as typeof fetch;
  return { fetchImpl, calls };
}

export const docUrl = (table: string, id: string) =>
  `${BASE}/ledgers/${L}/documents/${table}/${id}`;

export const rev = (
  seq: number,
  version: number,
  data: unknown,
  meta = { actor: "ca", reason: null as string | null, at: "2026-04-02T10:00:00Z" },
): RevisionJson => ({
  seq,
  table: "invoices",
  document_id: "d",
  version,
  deleted: false,
  superseded: false,
  leaf_hash: "ab".repeat(32),
  canonical: { meta, data } as RevisionJson["canonical"],
});

export const entry = (n: string, date: string, total: string, status = "issued") => ({
  invoice_id: `id-${n}`,
  number: n,
  date,
  buyer: `Buyer ${n}`,
  total,
  status,
  kind: "invoice",
});

export const indexDoc = (entries: unknown[]) =>
  rev(1, 0, { kind: "index", financial_year: 2025, entries });

// ---- Web view helpers (task 15.1) ----
import { indexId } from "../src/lib/index-id.js";

export const DOC = "inv-doc-1";
export const FY = 2025;
export const hexOf = (c: string) => c.repeat(64);
export const FILLED_NUMBERS = ["INV-1", "INV-2", "INV-3"];

/** A client over the fake fetch; returns the recorded calls too. */
export function clientOver(routes: Record<string, Route>) {
  const { fetchImpl, calls } = fakeFetch(routes);
  return { client: createApiClient(BASE, fetchImpl), calls, fetchImpl };
}

/** Route table holding the Index_Document of FY with the given entries. */
export async function indexRoutes(entries: unknown[]): Promise<Record<string, Route>> {
  return { [docUrl("index", await indexId(FY))]: { body: indexDoc(entries) } };
}

/** n revisions of one invoice; v0 base, v1 changes buyer and total, later ones change note only. */
export function invoiceHistory(n: number): RevisionJson[] {
  const base = { number: "INV-7", status: "issued", buyer: "Asha Traders", total: "100000" };
  return Array.from({ length: n }, (_, i) => {
    const data =
      i === 0
        ? base
        : i === 1
          ? { ...base, buyer: "Bharat Stores", total: "150000" }
          : { ...base, buyer: "Bharat Stores", total: "150000", note: `n${i}` };
    return rev(i + 1, i, data, {
      actor: `editor-${i}`,
      reason: `reason-${i}`,
      at: `2026-04-0${i + 1}T10:00:00Z`,
    });
  });
}

export const digestFor = (id: string, tipSeq: number) => ({
  id,
  tip_seq: tipSeq,
  tree_size: tipSeq,
  root: hexOf("c"),
  issued_at: "2026-04-10T10:00:00Z",
});

export const inclusionFor = (seq: number) => ({
  leaf_index: seq,
  tree_size: seq + 1,
  leaf_hash: hexOf("e"),
  path: [hexOf("1"), hexOf("2")],
});

export const pendingAnchor = (digestId: string) => ({
  state: "pending",
  digest_id: digestId,
  ledger: L,
  root: hexOf("c"),
  version: 1,
  attempts: 0,
  requested_at: 1,
  submitted_at: null,
});

export const historyUrl = (id = DOC) => `${docUrl("invoices", id)}/history`;
export const digestsUrl = `${BASE}/ledgers/${L}/digests`;
export const inclusionUrl = (seq: number, digest: string) =>
  `${BASE}/ledgers/${L}/proofs/inclusion?seq=${seq}&digest=${digest}`;
export const headUrl = (digest: string, id = DOC) =>
  `${docUrl("invoices", id)}/head?digest=${digest}`;
export const headFor = (seq: number, version: number) => ({
  version,
  seq,
  leaf_hash: hexOf("e"),
  inclusion: inclusionFor(seq),
});
export const anchorUrl = (digest: string) => `${BASE}/ledgers/${L}/anchors/${digest}`;

/**
 * Routes for the CA view of an invoice with n revisions. The smallest covering digest
 * is "dg-1" (tip n); "dg-0" is too small and "dg-2" is larger.
 */
export function caRoutes(n: number, withDigest = true): Record<string, Route> {
  const routes: Record<string, Route> = { [historyUrl()]: { body: invoiceHistory(n) } };
  const digests = withDigest
    ? [digestFor("dg-0", 0), digestFor("dg-2", n + 5), digestFor("dg-1", n)]
    : [digestFor("dg-0", 0)];
  routes[digestsUrl] = { body: digests };
  for (let seq = 1; seq <= n; seq++) {
    routes[inclusionUrl(seq, "dg-1")] = { body: inclusionFor(seq) };
  }
  routes[anchorUrl("dg-1")] = { body: pendingAnchor("dg-1") };
  // Head at the newest digest ("dg-2"): the last revision of invoiceHistory(n).
  if (withDigest) routes[headUrl("dg-2")] = { body: headFor(n, n - 1) };
  return routes;
}

// ---- Business view helper ----
import type { ApiClient } from "@kyrbeis/console-kit";
import { createApiClient } from "@kyrbeis/console-kit";
import { createElement } from "react";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { loadInvoiceList } from "../src/lib/invoiceList.js";

/** Loads FY's list through lib, then renders InvoiceList with it, the way the page does. */
export async function listView(client: ApiClient, fy: number = FY) {
  return createElement(InvoiceList, { list: await loadInvoiceList(client, L, fy), fy });
}
