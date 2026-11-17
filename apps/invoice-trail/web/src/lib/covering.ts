import type { DigestJson, RevisionJson } from "@kyrbeis/console-kit";

/** The digest with the smallest tip that still covers the revision, or null if none does. */
export function smallestCovering(
  digests: DigestJson[],
  rev: Pick<RevisionJson, "seq">,
): DigestJson | null {
  let best: DigestJson | null = null;
  for (const d of digests) {
    if (d.tip_seq >= rev.seq && (best === null || d.tip_seq < best.tip_seq)) best = d;
  }
  return best;
}

/** Most upstream proof requests the bundle route keeps in flight at once (H11.4). */
export const IN_FLIGHT = 8;

/** Maps with at most `limit` calls in flight; results keep the input order. */
export async function mapLimit<T, R>(
  items: T[],
  limit: number,
  fn: (item: T) => Promise<R>,
): Promise<R[]> {
  const out = new Array<R>(items.length);
  let next = 0;
  const worker = async () => {
    while (next < items.length) {
      const i = next++;
      out[i] = await fn(items[i] as T);
    }
  };
  await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
  return out;
}
