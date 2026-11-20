// Loads a proof bundle: history and digests (2 GETs), then N inclusion proofs and the anchor.
import { type ApiClient, anchorOrNull, type InclusionJson } from "@kyrbeis/console-kit";
import { assembleBundle, type Bundle } from "./bundle.js";
import { IN_FLIGHT, mapLimit } from "./covering.js";
import { loadCovered } from "./invoiceDetail.js";

export async function loadBundle(client: ApiClient, ledgerId: string, id: string): Promise<Bundle> {
  const { history, digest } = await loadCovered(client, ledgerId, id);
  if (digest === null) {
    return assembleBundle({
      documentId: id,
      history,
      inclusions: history.map(() => null),
      digest,
      anchor: null,
    });
  }
  const [inclusions, anchor] = await Promise.all([
    mapLimit(
      history,
      IN_FLIGHT,
      (r): Promise<InclusionJson | null> => client.inclusionProof(ledgerId, r.seq, digest.id),
    ),
    anchorOrNull(client.anchor(ledgerId, digest.id)),
  ]);
  return assembleBundle({ documentId: id, history, inclusions, digest, anchor });
}
