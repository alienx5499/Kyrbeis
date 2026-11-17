// Checks of one revision of a bundle against its digest. Returns a reason on failure, or null.

import type { PreimageInput } from "@kyrbeis/hash";
import { canonicalPreimage, fromHex, leafHash, toHex, verifyInclusion } from "@kyrbeis/hash";

export type Obj = Record<string, unknown>;

export interface DigestInfo {
  root: string;
  tip_seq: number;
  tree_size: number;
}

export function isObj(x: unknown): x is Obj {
  return typeof x === "object" && x !== null && !Array.isArray(x);
}

/** Position checks that need the neighbouring revision: version order and seq order. */
export function orderReason(rev: Obj, index: number, prevSeq: number | null): string | null {
  if (rev.version !== index)
    return `version ${String(rev.version)} found where ${index} was expected`;
  if (typeof rev.seq !== "number") return "seq is missing";
  if (prevSeq !== null && rev.seq <= prevSeq) return "seq does not increase";
  return null;
}

export async function revisionReason(
  rev: Obj,
  documentId: unknown,
  digest: DigestInfo | null,
): Promise<string | null> {
  const canonical = rev.canonical;
  if (!isObj(canonical)) return "canonical preimage is missing";
  if (canonical.document_id !== documentId) return "document_id differs from the bundle";
  if (canonical.seq !== rev.seq) return "seq differs from the canonical preimage";
  if (canonical.version !== rev.version) return "version differs from the canonical preimage";
  if (!digest) return "no digest covers this revision";
  if (typeof rev.seq !== "number" || rev.seq > digest.tip_seq)
    return "digest does not cover this seq";
  const inclusion = rev.inclusion;
  if (!isObj(inclusion)) return "no inclusion proof";
  if (inclusion.leaf_index !== rev.seq) return "leaf_index differs from seq";
  if (inclusion.tree_size !== digest.tree_size) return "proof tree_size differs from the digest";
  try {
    const leaf = await leafHash(canonicalPreimage(canonical as unknown as PreimageInput));
    if (toHex(leaf) !== rev.leaf_hash) return "leaf hash does not match the revision content";
    const path = (inclusion.path as string[]).map((h) => fromHex(h));
    const proof = { leaf_index: rev.seq, tree_size: digest.tree_size, path };
    const included = await verifyInclusion(leaf, proof, fromHex(digest.root));
    return included ? null : "inclusion proof does not reach the digest root";
  } catch (e) {
    return `revision cannot be checked: ${e instanceof Error ? e.message : "invalid input"}`;
  }
}
