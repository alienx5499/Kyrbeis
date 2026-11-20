import {
  type AnchorJson,
  type ApiClient,
  anchorOrNull,
  type DigestJson,
  type InclusionJson,
  MALFORMED,
  type RevisionJson,
  smallestCovering,
} from "@kyrbeis/console-kit";
import { type Limited, limiter } from "./limit.js";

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

/** What a caller has already read: the digests, and the limiter it shares. */
export interface Known {
  digests?: DigestJson[];
  run?: Limited;
}

/** At most 4 requests in 2 waves: history with digests (unless known), then proof with anchor. */
export async function loadAction(
  client: ApiClient,
  ledgerId: string,
  actionId: string,
  known: Known = {},
): Promise<ActionDetail> {
  const run = known.run ?? limiter();
  const [history, digests] = await Promise.all([
    run(() => client.history(ledgerId, "actions", actionId)),
    known.digests ?? run(() => client.digests(ledgerId)),
  ]);
  const revision = history[history.length - 1];
  if (revision === undefined) throw MALFORMED;

  const digest = smallestCovering(digests, revision.seq);
  if (digest === undefined) return { history, revision };

  const [proof, anchor] = await Promise.all([
    run(() => client.inclusionProof(ledgerId, revision.seq, digest.id)),
    anchorOrNull(run(() => client.anchor(ledgerId, digest.id))),
  ]);
  return anchor === null
    ? { history, revision, digest, proof }
    : { history, revision, digest, proof, anchor };
}
