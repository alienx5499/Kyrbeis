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

/** The probed years, newest first: the current one and the FY_WINDOW - 1 before it. */
export function fyWindow(today: Date): number[] {
  const first = currentFy(today);
  return Array.from({ length: FY_WINDOW }, (_, i) => first - i);
}
