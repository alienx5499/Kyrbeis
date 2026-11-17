// A real ledger tree built from canonical preimages, so a revision's content hashes to its proved leaf.

import type { PreimageInput } from "@kyrbeis/hash";
import {
  canonicalPreimage,
  fromHex,
  leafHash,
  merkleRoot,
  toHex,
  verifyInclusion,
} from "@kyrbeis/hash";

export function preimage(seq: number, version: number): PreimageInput {
  return {
    v: 1,
    ledger: "demo",
    seq,
    block_height: 0,
    table: "invoices",
    document_id: "0192000a-0000-7000-8000-00000000000a",
    version,
    op: "put",
    meta: { actor: `actor-${version}`, reason: null, at: `2025-02-0${version}T10:00:00Z` },
    data: { amount: 100 + seq },
  };
}

/** RFC 6962 audit path for leaf m in leaves (largest power of two below n splits the tree). */
async function auditPath(m: number, leaves: Uint8Array[]): Promise<Uint8Array[]> {
  const n = leaves.length;
  if (n <= 1) return [];
  let k = 1;
  while (k * 2 < n) k *= 2;
  return m < k
    ? [...(await auditPath(m, leaves.slice(0, k))), await merkleRoot(leaves.slice(k))]
    : [...(await auditPath(m - k, leaves.slice(k))), await merkleRoot(leaves.slice(0, k))];
}

/** Inclusion case for leaf seq in a tree of size leaves; canonical for seq uses version. */
export async function realCase(seq: number, size: number, version = 1) {
  const pre = Array.from({ length: size }, (_, i) => preimage(i, i === seq ? version : 1));
  const leaves = await Promise.all(pre.map((p) => leafHash(canonicalPreimage(p))));
  const root = await merkleRoot(leaves);
  const path = await auditPath(seq, leaves);
  const leaf = leaves[seq] as Uint8Array;
  if (!(await verifyInclusion(leaf, { leaf_index: seq, tree_size: size, path }, root)))
    throw new Error("bad test tree");
  const leafHex = toHex(leaf);
  return {
    leafOf: async (i: number, v: number) =>
      toHex(await leafHash(canonicalPreimage(preimage(i, v)))),
    revision: { seq, leaf_hash: leafHex, canonical: pre[seq] as PreimageInput },
    proof: {
      leaf_index: seq,
      tree_size: size,
      leaf_hash: leafHex,
      path: path.map((p) => toHex(p)),
    },
    digest: { id: `digest-${size}`, tip_seq: size - 1, tree_size: size, root: toHex(root) },
    fromHex,
  };
}
