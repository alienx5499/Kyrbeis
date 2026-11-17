// A Merkle tree of n identical leaves, for sizes far too large to list.
//
// If every leaf equals one hash L, the root of any subtree depends only on its
// size s. rootOf(s) is memoised by s, and the proofs recurse on sizes and
// indices only (RFC 6962 PATH and SUBPROOF with mth(slice) replaced by
// rootOf(size)). A tree of 2^40 leaves costs about 80 digests.
// Sizes reach 2^53 - 1, so only Math arithmetic is used: no bit operations.

import type { ConsistencyProof, InclusionProof } from "../../src/index.js";
import { emptyRoot, nodeHash } from "../../src/index.js";
import { type Hash, splitPoint } from "./reference.js";

export interface UniformTree {
  /** The one leaf hash every leaf of the tree equals. */
  readonly leaf: Hash;
  /** MTH of `size` identical leaves. */
  rootOf(size: number): Promise<Hash>;
  /** PATH(index, D[size]) with the same entry order as reference.ts. */
  inclusionPath(index: number, size: number): Promise<Hash[]>;
  /** PROOF(old, D[size]) = SUBPROOF(old, D[size], true). */
  consistencyPath(old: number, size: number): Promise<Hash[]>;
  /** A complete inclusion proof object. */
  inclusionProof(index: number, size: number): Promise<InclusionProof>;
  /** A complete consistency proof object. */
  consistencyProof(old: number, size: number): Promise<ConsistencyProof>;
}

function requireSize(name: string, x: number, lo: number): void {
  if (!Number.isSafeInteger(x) || x < lo) {
    throw new RangeError(`uniform tree: bad ${name} ${x}`);
  }
}

export function uniformTree(leaf: Hash): UniformTree {
  const memo = new Map<number, Hash>();

  async function rootOf(size: number): Promise<Hash> {
    requireSize("size", size, 0);
    if (size === 0) {
      return emptyRoot();
    }
    if (size === 1) {
      return leaf;
    }
    const known = memo.get(size);
    if (known !== undefined) {
      return known;
    }
    const k = splitPoint(size);
    const root = await nodeHash(await rootOf(k), await rootOf(size - k));
    memo.set(size, root);
    return root;
  }

  async function inclusionPath(index: number, size: number): Promise<Hash[]> {
    requireSize("size", size, 1);
    requireSize("index", index, 0);
    if (index >= size) {
      throw new RangeError(`uniform tree: index ${index} not below size ${size}`);
    }
    if (size === 1) {
      return [];
    }
    const k = splitPoint(size);
    if (index < k) {
      return [...(await inclusionPath(index, k)), await rootOf(size - k)];
    }
    return [...(await inclusionPath(index - k, size - k)), await rootOf(k)];
  }

  async function subproof(m: number, size: number, b: boolean): Promise<Hash[]> {
    if (m === size) {
      return b ? [] : [await rootOf(size)];
    }
    const k = splitPoint(size);
    if (m <= k) {
      return [...(await subproof(m, k, b)), await rootOf(size - k)];
    }
    return [...(await subproof(m - k, size - k, false)), await rootOf(k)];
  }

  async function consistencyPath(old: number, size: number): Promise<Hash[]> {
    requireSize("old size", old, 1);
    requireSize("size", size, 1);
    if (old > size) {
      throw new RangeError(`uniform tree: old size ${old} above size ${size}`);
    }
    return subproof(old, size, true);
  }

  return {
    leaf,
    rootOf,
    inclusionPath,
    consistencyPath,
    async inclusionProof(index, size) {
      return { leaf_index: index, tree_size: size, path: await inclusionPath(index, size) };
    },
    async consistencyProof(old, size) {
      return { old_size: old, new_size: size, path: await consistencyPath(old, size) };
    },
  };
}
