import type { ApiClient, DigestJson, ReportJson } from "@kyrbeis/console-kit";

export type HeadCheck =
  | { state: "confirmed" }
  | { state: "hidden"; report: ReportJson }
  | { state: "unchecked" };

/** The digest with the highest tip: the widest window the ledger vouches for. */
export function newestDigest(digests: DigestJson[]): DigestJson | null {
  let best: DigestJson | null = null;
  for (const d of digests) if (best === null || d.tip_seq > best.tip_seq) best = d;
  return best;
}

/**
 * Online head check (H2.4): asks the ledger for the newest revision at its newest
 * digest and compares the version with the newest one shown. A newer head means a
 * revision is missing from the history shown.
 */
export async function checkHead(
  client: ApiClient,
  ledgerId: string,
  id: string,
  digests: DigestJson[],
  shown: { version: number; seq: number },
): Promise<HeadCheck> {
  const digest = newestDigest(digests);
  if (digest === null || digest.tip_seq < shown.seq) return { state: "unchecked" };
  const head = await client.head(ledgerId, "invoices", id, digest.id);
  if (head.version <= shown.version) return { state: "confirmed" };
  return {
    state: "hidden",
    report: {
      findings: [{ kind: "revision_missing", seq: head.seq }],
      incomplete: [],
      truncated: false,
      clean: false,
      complete: true,
    },
  };
}
