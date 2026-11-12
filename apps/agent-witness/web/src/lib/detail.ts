import {
  ApiError,
  type AnchorJson,
  type ApiClient,
  type DigestJson,
  type InclusionJson,
  type RevisionJson,
} from "@kyrbeis/console-kit";
import { DEFAULT_LEDGER } from "./timeline.js";

export interface ActionDetail {
  /** Every revision of the action document, oldest first, for RevisionHistory. */
  history: RevisionJson[];
  /** The newest revision, the one the proof and anchor cover. */
  revision: RevisionJson;
  /** Smallest digest whose tip covers the revision; absent until one exists. */
  digest?: DigestJson;
  /** Inclusion proof for ProofPath; absent without a covering digest. */
  proof?: InclusionJson;
  /** Anchor for AnchorBadge; absent when there is no digest or no anchor yet. */
  anchor?: AnchorJson;
}

/** The covering digest with the smallest `tip_seq` that is at least `seq`. */
export function smallestCovering(digests: DigestJson[], seq: number): DigestJson | undefined {
  let best: DigestJson | undefined;
  for (const d of digests) {
    if (d.tip_seq >= seq && (best === undefined || d.tip_seq < best.tip_seq)) best = d;
  }
  return best;
}

export async function loadAction(client: ApiClient, actionId: string): Promise<ActionDetail>;
export async function loadAction(
  client: ApiClient,
  ledgerId: string,
  actionId: string,
): Promise<ActionDetail>;
export async function loadAction(
  client: ApiClient,
  a: string,
  b?: string,
): Promise<ActionDetail> {
  const ledgerId = b === undefined ? DEFAULT_LEDGER : a;
  const actionId = b === undefined ? a : b;

  const history = await client.history(ledgerId, "actions", actionId);
  const revision = history[history.length - 1];
  if (revision === undefined) throw new Error("malformed history: empty");

  const digest = smallestCovering(await client.digests(ledgerId), revision.seq);
  if (digest === undefined) return { history, revision };

  const proof = await client.inclusionProof(ledgerId, revision.seq, digest.id);
  try {
    const anchor = await client.anchor(ledgerId, digest.id);
    return { history, revision, digest, proof, anchor };
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") {
      return { history, revision, digest, proof };
    }
    throw e;
  }
}
