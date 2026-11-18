// Loads everything the CA view shows: 5 GETs (history, digests, newest proof, anchor, head).
import {
  type AnchorJson,
  type ApiClient,
  ApiError,
  type DigestJson,
  type InclusionJson,
  type RevisionJson,
} from "@kyrbeis/console-kit";
import { smallestCovering } from "./covering.js";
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

async function anchorOrUndefined(p: Promise<AnchorJson>): Promise<AnchorJson | undefined> {
  try {
    return await p;
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") return undefined;
    throw e;
  }
}

export async function loadInvoiceDetail(
  client: ApiClient,
  ledgerId: string,
  id: string,
): Promise<InvoiceDetailResult> {
  try {
    const history = await client.history(ledgerId, "invoices", id);
    const digests = await client.digests(ledgerId);
    const view = toInvoiceView(history);
    const newestRev = history[history.length - 1];
    if (newestRev === undefined) throw new Error("empty history");
    const digest = smallestCovering(digests, newestRev);
    let proof: InclusionJson | undefined;
    let anchor: AnchorJson | undefined;
    let head: HeadCheck = { state: "unchecked" };
    if (digest !== null) {
      [proof, anchor, head] = await Promise.all([
        client.inclusionProof(ledgerId, newestRev.seq, digest.id),
        anchorOrUndefined(client.anchor(ledgerId, digest.id)),
        checkHead(client, ledgerId, id, digests, newestRev),
      ]);
    }
    return { id, view, history, digest, proof, anchor, head };
  } catch (e) {
    if (e instanceof ApiError) return { error: e };
    throw e;
  }
}
