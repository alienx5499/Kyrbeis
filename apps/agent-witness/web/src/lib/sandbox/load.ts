import {
  type ApiClient,
  type DigestJson,
  type InclusionJson,
  type ReportJson,
  smallestCovering,
} from "@kyrbeis/console-kit";
import { findingRef, type RowRef, readRows, type SandboxRow } from "./rows.js";

/** At most this many revision_altered findings get an inclusion proof (D14.3). */
export const MAX_PROOFS = 3;

/** The inclusion proof of one altered revision, or null when no digest covers it. */
export interface FindingProof {
  ref: RowRef;
  seq: number;
  /** The leaf recomputed from the altered row (the finding's actual leaf). */
  actualLeaf: string;
  proof: InclusionJson | null;
  /** The smallest digest covering the revision; the proof is against it. */
  digest: DigestJson | null;
}

export interface SandboxView {
  rows: SandboxRow[];
  report: ReportJson;
  proofs: FindingProof[];
}

/**
 * A query. Request count is fixed and bounded: verify (1) + 12 demo rows + digests (1, only when a
 * revision_altered finding exists) + one inclusion proof per such finding, capped at MAX_PROOFS (3).
 * At most 1 + 12 + 1 + 3 = 17 requests; none write.
 */
export async function loadSandbox(client: ApiClient, ledgerId: string): Promise<SandboxView> {
  const [report, rows] = await Promise.all([client.verify(ledgerId), readRows(client, ledgerId)]);
  const altered = report.findings
    .flatMap((f) => (f.kind === "revision_altered" ? [f] : []))
    .slice(0, MAX_PROOFS);
  if (altered.length === 0) return { rows, report, proofs: [] };
  const digests = await client.digests(ledgerId);
  const proofs = await Promise.all(
    altered.map(async (f): Promise<FindingProof> => {
      const digest = smallestCovering(digests, f.seq) ?? null;
      const proof =
        digest === null ? null : await client.inclusionProof(ledgerId, f.seq, digest.id);
      return { ref: findingRef(f) as RowRef, seq: f.seq, actualLeaf: f.actual_leaf, proof, digest };
    }),
  );
  return { rows, report, proofs };
}
