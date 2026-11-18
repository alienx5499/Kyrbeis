// The one check that a revision matches its inclusion proof and digest (trust-fixes T9).
// The console and the offline Verifier both call it, so they cannot disagree. It adds no
// hashing rule: it uses `canonicalPreimage`, `leafHash` and `verifyInclusion` as they are.

import { fromHex, toHex } from "./bytes.js";
import { leafHash } from "./hashes.js";
import { canonicalPreimage } from "./preimage.js";
import type { PreimageInput } from "./types.js";
import { verifyInclusion } from "./verify.js";

/** The part that failed: the leaf (content, hash or position), a path node, or the root. */
export type RevisionPart = "leaf" | "path" | "root";

export interface RevisionToCheck {
  /** Checked against `leaf_hash` when present; leave it out only for content-free demos. */
  canonical?: unknown;
  leaf_hash: string;
  seq: number;
}

export interface InclusionToCheck {
  leaf_index: number;
  tree_size: number;
  path: readonly string[];
  /** When present it must equal the revision's `leaf_hash` (either letter case). */
  leaf_hash?: string;
}

export interface DigestToCheck {
  root: string;
  tree_size: number;
}

const HEX64 = /^[0-9a-fA-F]{64}$/;

const isHex64 = (x: unknown): x is string => typeof x === "string" && HEX64.test(x);

/**
 * Returns null when the revision is proven, otherwise the first part that failed.
 * Rules: hex is compared in lower case; the proof and digest tree sizes are equal;
 * `seq < tree_size` (so size 0 always fails); `leaf_index === seq`. Never throws.
 */
export async function verifyRevision(
  revision: RevisionToCheck,
  inclusion: InclusionToCheck,
  digest: DigestToCheck,
): Promise<RevisionPart | null> {
  try {
    return await check(revision, inclusion, digest);
  } catch {
    return "root";
  }
}

async function check(
  revision: RevisionToCheck,
  inclusion: InclusionToCheck,
  digest: DigestToCheck,
): Promise<RevisionPart | null> {
  const proofLeaf = inclusion.leaf_hash ?? revision.leaf_hash;
  if (!isHex64(revision.leaf_hash) || !isHex64(proofLeaf)) return "leaf";
  if (!Array.isArray(inclusion.path) || !inclusion.path.every(isHex64)) return "path";
  if (!isHex64(digest.root)) return "root";
  if (revision.leaf_hash.toLowerCase() !== proofLeaf.toLowerCase()) return "leaf";
  const { seq } = revision;
  if (!Number.isSafeInteger(seq) || seq < 0 || inclusion.leaf_index !== seq) return "leaf";
  if (!Number.isSafeInteger(inclusion.tree_size) || seq >= inclusion.tree_size) return "leaf";
  if (inclusion.tree_size !== digest.tree_size) return "root";
  if (revision.canonical !== undefined) {
    let content: string;
    try {
      content = toHex(await leafHash(canonicalPreimage(revision.canonical as PreimageInput)));
    } catch {
      return "leaf";
    }
    if (content !== revision.leaf_hash.toLowerCase()) return "leaf";
  }
  const included = await verifyInclusion(
    fromHex(proofLeaf),
    {
      leaf_index: inclusion.leaf_index,
      tree_size: inclusion.tree_size,
      path: inclusion.path.map((node) => fromHex(node)),
    },
    fromHex(digest.root),
  );
  return included ? null : "root";
}
