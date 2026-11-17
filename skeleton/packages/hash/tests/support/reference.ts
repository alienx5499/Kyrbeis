// Independent reference prover over real leaf arrays (RFC 6962 sections 2.1,
// 2.1.1 and 2.1.2). It shares no code with src/verify.ts: only the hash
// functions from src are used. Leaf arrays are small, so plain recursion and
// slices are fine. No bit operations.

import type { ConsistencyProof, InclusionProof } from "../../src/index.js";
import { emptyRoot, leafHash, nodeHash } from "../../src/index.js";
import { utf8 } from "./vectors.js";

export type Hash = Uint8Array;

/** The largest power of two strictly less than n, for n >= 2. Found by doubling. */
export function splitPoint(n: number): number {
  let k = 1;
  while (k * 2 < n) {
    k *= 2;
  }
  return k;
}

/** MTH, RFC 6962 section 2.1: the Merkle tree hash of a list of leaf hashes. */
export async function mth(leaves: readonly Hash[]): Promise<Hash> {
  if (leaves.length === 0) {
    return emptyRoot();
  }
  const [only] = leaves;
  if (leaves.length === 1 && only !== undefined) {
    return only;
  }
  const k = splitPoint(leaves.length);
  return nodeHash(await mth(leaves.slice(0, k)), await mth(leaves.slice(k)));
}

/** PATH(m, D[n]), RFC 6962 section 2.1.1: the audit path of leaf m. */
export async function inclusionPath(m: number, leaves: readonly Hash[]): Promise<Hash[]> {
  if (leaves.length <= 1) {
    return [];
  }
  const k = splitPoint(leaves.length);
  if (m < k) {
    return [...(await inclusionPath(m, leaves.slice(0, k))), await mth(leaves.slice(k))];
  }
  return [...(await inclusionPath(m - k, leaves.slice(k))), await mth(leaves.slice(0, k))];
}

/** SUBPROOF(m, D[n], b), RFC 6962 section 2.1.2. `b` is true only at the top call. */
async function subproof(m: number, leaves: readonly Hash[], b: boolean): Promise<Hash[]> {
  const n = leaves.length;
  if (m === n) {
    return b ? [] : [await mth(leaves)];
  }
  const k = splitPoint(n);
  if (m <= k) {
    return [...(await subproof(m, leaves.slice(0, k), b)), await mth(leaves.slice(k))];
  }
  return [...(await subproof(m - k, leaves.slice(k), false)), await mth(leaves.slice(0, k))];
}

/** PROOF(old, D[n]) = SUBPROOF(old, D[n], true): the consistency path. */
export function consistencyPath(old: number, leaves: readonly Hash[]): Promise<Hash[]> {
  return subproof(old, leaves, true);
}

/** `n` distinct leaf hashes: leafHash of the UTF-8 of "ref-leaf-<i>". */
export async function makeLeaves(n: number): Promise<Hash[]> {
  const out: Hash[] = [];
  for (let i = 0; i < n; i++) {
    out.push(await leafHash(utf8(`ref-leaf-${i}`)));
  }
  return out;
}

/** A valid inclusion case: the leaf, its proof and the root of the first `size` leaves. */
export interface InclusionCase {
  leaf: Hash;
  proof: InclusionProof;
  root: Hash;
}

/** A valid consistency case: both roots and the proof. */
export interface ConsistencyCase {
  oldRoot: Hash;
  newRoot: Hash;
  proof: ConsistencyProof;
}

export async function inclusionCase(
  leaves: readonly Hash[],
  index: number,
  size: number,
): Promise<InclusionCase> {
  const tree = leaves.slice(0, size);
  const leaf = tree[index];
  if (leaf === undefined) {
    throw new Error(`test helper: no leaf ${index} in a tree of ${size}`);
  }
  return {
    leaf,
    proof: { leaf_index: index, tree_size: size, path: await inclusionPath(index, tree) },
    root: await mth(tree),
  };
}

export async function consistencyCase(
  leaves: readonly Hash[],
  oldSize: number,
  newSize: number,
): Promise<ConsistencyCase> {
  const tree = leaves.slice(0, newSize);
  return {
    oldRoot: await mth(tree.slice(0, oldSize)),
    newRoot: await mth(tree),
    proof: {
      old_size: oldSize,
      new_size: newSize,
      path: await consistencyPath(oldSize, tree),
    },
  };
}
