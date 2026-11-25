const FIRST_WAIT_MS = 300;
const GROWTH = 3;
const JITTER = 0.2;
const MAX_RETRY_AFTER_MS = 2000;

/** Wait before the next attempt: Retry-After seconds (capped) when given, else 300ms, 900ms, ... with +-20% jitter. */
export function backoffMs(
  attempt: number,
  retryAfter: string | null,
  random: () => number,
): number {
  // shortcut: only the seconds form of Retry-After, add HTTP-date if the ledger ever sends one
  const seconds = retryAfter === null || retryAfter.trim() === "" ? Number.NaN : Number(retryAfter);
  if (seconds >= 0) return Math.min(seconds * 1000, MAX_RETRY_AFTER_MS);
  const base = FIRST_WAIT_MS * GROWTH ** (attempt - 1);
  return Math.round(base * (1 - JITTER + 2 * JITTER * random()));
}
