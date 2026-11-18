// Checks of one revision of a bundle against its digest. Returns a reason on failure, or null.

import type { RevisionPart } from "@kyrbeis/hash";
import { verifyRevision } from "@kyrbeis/hash";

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

const PART_REASON: Record<RevisionPart, string> = {
  leaf: "leaf hash does not match the revision content",
  path: "inclusion path holds a value that is not valid hex",
  root: "inclusion proof does not reach the digest root",
};

/** Wording only: the shared check decides; this picks the sentence that names the rule. */
function reasonFor(part: RevisionPart, seq: number, inclusion: Obj, digest: DigestInfo): string {
  if (part === "leaf" && inclusion.leaf_index !== seq) return "leaf_index differs from seq";
  if (part !== "path" && seq >= digest.tree_size) return "digest does not cover this seq";
  if (part === "root" && inclusion.tree_size !== digest.tree_size)
    return "proof tree_size differs from the digest";
  return PART_REASON[part];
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
  if (typeof rev.seq !== "number") return "seq is missing";
  const inclusion = rev.inclusion;
  if (!isObj(inclusion)) return "no inclusion proof";
  if (typeof rev.leaf_hash !== "string" || !Array.isArray(inclusion.path))
    return "revision cannot be checked: invalid input";
  try {
    const part = await verifyRevision(
      { canonical, leaf_hash: rev.leaf_hash, seq: rev.seq },
      {
        leaf_index: inclusion.leaf_index as number,
        tree_size: inclusion.tree_size as number,
        path: inclusion.path as string[],
        ...(typeof inclusion.leaf_hash === "string" ? { leaf_hash: inclusion.leaf_hash } : {}),
      },
      digest,
    );
    return part === null ? null : reasonFor(part, rev.seq, inclusion, digest);
  } catch (e) {
    return `revision cannot be checked: ${e instanceof Error ? e.message : "invalid input"}`;
  }
}
