// Loads everything the CA view shows: 5 GETs in 2 waves (history and digests, then proof, anchor, head).
import {
  type AnchorJson,
  type ApiClient,
  ApiError,
  anchorOrNull,
  type DigestJson,
  type InclusionJson,
  MALFORMED,
  type RevisionJson,
  smallestCovering,
} from "@kyrbeis/console-kit";
import { checkHead, type HeadCheck } from "./head.js";
import { type InvoiceView, toInvoiceView } from "./translate.js";

export interface InvoiceDetailData {
  id: string;
  view: InvoiceView;
  history: RevisionJson[];
  digest: DigestJson | null;
  proof: InclusionJson | undefined;
  anchor: AnchorJson | undefined;
  head: HeadCheck;
}

export type InvoiceDetailResult = InvoiceDetailData | { error: ApiError };

/** An invoice's history, the ledger's digests and the smallest digest covering the newest revision. */
export interface Covered {
  history: RevisionJson[];
  digests: DigestJson[];
  newest: RevisionJson;
  digest: DigestJson | null;
}

/** 2 GETs in parallel; shared by the CA view and the proof bundle. An empty history is malformed. */
export async function loadCovered(
  client: ApiClient,
  ledgerId: string,
  id: string,
): Promise<Covered> {
  const [history, digests] = await Promise.all([
    client.history(ledgerId, "invoices", id),
    client.digests(ledgerId),
  ]);
  const newest = history[history.length - 1];
  if (newest === undefined) throw MALFORMED;
  return { history, digests, newest, digest: smallestCovering(digests, newest.seq) ?? null };
}

export async function loadInvoiceDetail(
  client: ApiClient,
  ledgerId: string,
  id: string,
): Promise<InvoiceDetailResult> {
  try {
    const { history, digests, newest, digest } = await loadCovered(client, ledgerId, id);
    const view = toInvoiceView(history);
    let proof: InclusionJson | undefined;
    let anchor: AnchorJson | null = null;
    let head: HeadCheck = { state: "unchecked" };
    if (digest !== null) {
      [proof, anchor, head] = await Promise.all([
        client.inclusionProof(ledgerId, newest.seq, digest.id),
        anchorOrNull(client.anchor(ledgerId, digest.id)),
        checkHead(client, ledgerId, id, digests, newest),
      ]);
    }
    return { id, view, history, digest, proof, anchor: anchor ?? undefined, head };
  } catch (e) {
    if (e instanceof ApiError) return { error: e };
    throw e;
  }
}
