import type { ApiClient } from "@kyrbeis/console-kit";
import { loadInvoiceRows } from "./translate.js";

/** How many financial years the home page probes: the current one and the four before it. */
export const FY_WINDOW = 5;

/** Indian financial year starts in April; the year it starts in names it. */
export function currentFy(today: Date): number {
  return today.getUTCMonth() >= 3 ? today.getUTCFullYear() : today.getUTCFullYear() - 1;
}

/** A `?fy=` value: exactly four digits, else null. */
export function parseFy(raw: string | string[] | undefined): number | null {
  return typeof raw === "string" && /^\d{4}$/.test(raw) ? Number(raw) : null;
}

/** Years in the window that have at least one index entry, newest first. One GET per year, in parallel. */
export async function yearsWithInvoices(
  client: ApiClient,
  ledgerId: string,
  today: Date,
): Promise<number[]> {
  const first = currentFy(today);
  const window = Array.from({ length: FY_WINDOW }, (_, i) => first - i);
  const counts = await Promise.all(
    window.map(async (fy) => (await loadInvoiceRows(client, ledgerId, fy)).length),
  );
  return window.filter((_, i) => (counts[i] ?? 0) > 0);
}
