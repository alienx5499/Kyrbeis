import { type ApiClient, ApiError, type RevisionJson } from "@kyrbeis/console-kit";
import { indexId } from "./index-id.js";

export interface InvoiceRow {
  invoiceId: string;
  number: string;
  date: string;
  buyer: string;
  total: string;
  status: string;
  kind: string;
}

export interface RevisionView {
  seq: number;
  version: number;
  actor: string;
  reason: string | null;
  at: string;
  data: Record<string, unknown>;
}

export interface InvoiceView {
  number: string;
  status: string;
  current: Record<string, unknown>;
  revisions: RevisionView[];
}

function record(data: unknown, what: string): Record<string, unknown> {
  if (typeof data !== "object" || data === null || Array.isArray(data)) {
    throw new Error(`malformed ${what}`);
  }
  return data as Record<string, unknown>;
}

function str(r: Record<string, unknown>, key: string, what: string): string {
  const v = r[key];
  if (typeof v !== "string") throw new Error(`malformed ${what}: ${key}`);
  return v;
}

function dataOf(rev: RevisionJson): Record<string, unknown> {
  return record(record(rev.canonical, "revision").data, "revision data");
}

function toRow(raw: unknown): InvoiceRow {
  const r = record(raw, "index entry");
  return {
    invoiceId: str(r, "invoice_id", "index entry"),
    number: str(r, "number", "index entry"),
    date: str(r, "date", "index entry"),
    buyer: str(r, "buyer", "index entry"),
    total: str(r, "total", "index entry"),
    status: str(r, "status", "index entry"),
    kind: str(r, "kind", "index entry"),
  };
}

function compare(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

/** Index document -> rows, sorted once by date then number. */
export function toInvoiceRows(indexDoc: RevisionJson): InvoiceRow[] {
  const data = dataOf(indexDoc);
  if (data.kind !== "index") throw new Error("malformed index: kind");
  const entries = data.entries;
  if (!Array.isArray(entries)) throw new Error("malformed index: entries");
  return entries.map(toRow).sort((x, y) => compare(x.date, y.date) || compare(x.number, y.number));
}

/** One document() request; a missing index is the empty state. */
export async function loadInvoiceRows(
  client: ApiClient,
  ledgerId: string,
  fy: number,
): Promise<InvoiceRow[]> {
  try {
    return toInvoiceRows(await client.document(ledgerId, "index", await indexId(fy)));
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_document") return [];
    throw e;
  }
}

function toRevisionView(rev: RevisionJson): RevisionView {
  const canonical = record(rev.canonical, "revision");
  const meta = record(canonical.meta, "revision meta");
  const reason = meta.reason;
  if (reason !== null && typeof reason !== "string")
    throw new Error("malformed revision meta: reason");
  return {
    seq: rev.seq,
    version: rev.version,
    actor: str(meta, "actor", "revision meta"),
    reason,
    at: str(meta, "at", "revision meta"),
    data: dataOf(rev),
  };
}

/** Document history -> invoice view, revisions in stored order. */
export function toInvoiceView(history: RevisionJson[]): InvoiceView {
  if (history.length === 0) throw new Error("empty history");
  const revisions = history.map(toRevisionView);
  const newest = revisions[revisions.length - 1];
  if (newest === undefined) throw new Error("empty history");
  const current = newest.data;
  return {
    number: str(current, "number", "invoice"),
    status: str(current, "status", "invoice"),
    current,
    revisions,
  };
}
