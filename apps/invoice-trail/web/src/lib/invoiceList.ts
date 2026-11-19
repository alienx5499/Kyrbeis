// Loads what the business view shows: one index GET per probed year, reused for the shown year.
import { type ApiClient, ApiError } from "@kyrbeis/console-kit";
import { fyWindow } from "./fy.js";
import { type InvoiceRow, loadInvoiceRows } from "./translate.js";

export type InvoiceListResult = { rows: InvoiceRow[]; total: string } | { error: ApiError };

export interface InvoiceHome {
  /** Years with invoices (or an index that could not be read), newest first. */
  years: number[];
  fy: number;
  list: InvoiceListResult;
}

/** Exact paisa sum; totals are integer strings, checked by the translation layer. */
export function sumPaisa(rows: InvoiceRow[]): string {
  return rows.reduce((sum, r) => sum + BigInt(r.total), 0n).toString();
}

/** One index GET; an ApiError (including malformed data) becomes `{ error }`. */
export async function loadInvoiceList(
  client: ApiClient,
  ledgerId: string,
  fy: number,
): Promise<InvoiceListResult> {
  try {
    const rows = await loadInvoiceRows(client, ledgerId, fy);
    return { rows, total: sumPaisa(rows) };
  } catch (e) {
    if (e instanceof ApiError) return { error: e };
    throw e;
  }
}

/** A year is listed when it has rows, or when its index is there but unreadable, so its error shows. */
function listed(r: InvoiceListResult): boolean {
  return "error" in r ? r.error.code === "malformed" : r.rows.length > 0;
}

/** Probes the window in parallel, picks the asked or newest year, and reuses its probe. */
export async function loadInvoiceHome(
  client: ApiClient,
  ledgerId: string,
  today: Date,
  asked: number | null,
): Promise<InvoiceHome> {
  const window = fyWindow(today);
  const probes = await Promise.all(window.map((fy) => loadInvoiceList(client, ledgerId, fy)));
  const years = window.filter((_, i) => listed(probes[i] as InvoiceListResult));
  const fy = asked ?? years[0] ?? (window[0] as number);
  const probed = probes[window.indexOf(fy)];
  return { years, fy, list: probed ?? (await loadInvoiceList(client, ledgerId, fy)) };
}
