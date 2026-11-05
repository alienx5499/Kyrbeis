// The two proof verifiers: RFC 9162 sections 2.1.3.2 (inclusion) and 2.1.4.2
// (consistency), translated from `verify.rs` in kyrbeis-ledger. They use only their
// arguments and `nodeHash`, return a boolean for every input and never reject.

import { equal, isHash32 } from "./bytes.js";
import { nodeHash } from "./hashes.js";
import { half, isOdd, isPowerOfTwo, isSize } from "./sizes.js";
import type { ConsistencyProof, InclusionProof } from "./types.js";

/** One above the 64 levels of a size below 2^53: a valid path never holds more hashes. */
const MAX_PATH_LEN = 65;

/** True when `path` is an array of at most 65 entries that are all 32-byte hashes. */
function isPath(path: unknown): path is Uint8Array[] {
  return Array.isArray(path) && path.length <= MAX_PATH_LEN && path.every(isHash32);
}

/**
 * Checks that the leaf at `proof.leaf_index` is in the tree of `proof.tree_size` leaves
 * with root `root`. Resolves to false for every input that is not a valid proof.
 */
export async function verifyInclusion(
  leaf: Uint8Array,
  proof: InclusionProof,
  root: Uint8Array,
): Promise<boolean> {
  try {
    return await inclusion(leaf, proof, root);
  } catch {
    return false;
  }
}

/**
 * Checks that the tree of `proof.new_size` leaves with root `newRoot` contains the tree of
 * `proof.old_size` leaves with root `oldRoot`. Resolves to false for every input that is
 * not a valid proof.
 */
export async function verifyConsistency(
  oldRoot: Uint8Array,
  newRoot: Uint8Array,
  proof: ConsistencyProof,
): Promise<boolean> {
  try {
    return await consistency(oldRoot, newRoot, proof);
  } catch {
    return false;
  }
}

async function inclusion(
  leaf: Uint8Array,
  proof: InclusionProof,
  root: Uint8Array,
): Promise<boolean> {
  const { leaf_index, tree_size, path } = proof;
  if (!isHash32(leaf) || !isHash32(root) || !isSize(leaf_index) || !isSize(tree_size)) {
    return false;
  }
  // Step 1. This also rejects tree_size 0, because no index is below 0.
  if (leaf_index >= tree_size || !isPath(path)) {
    return false;
  }
  let f = leaf_index;
  let s = tree_size - 1; // step 2. tree_size >= 1 here, so no underflow
  let r = leaf; // step 3
  for (const p of path) {
    // step 4
    if (s === 0) {
      return false; // 4a. more hashes than the sizes allow
    }
    if (isOdd(f) || f === s) {
      // 4b
      r = await nodeHash(p, r);
      if (!isOdd(f)) {
        // 4b ii. shift both until the lowest bit of f is set or f is 0
        while (!isOdd(f) && f !== 0) {
          f = half(f);
          s = half(s);
        }
      }
    } else {
      r = await nodeHash(r, p);
    }
    f = half(f); // 4c
    s = half(s);
  }
  return s === 0 && equal(r, root); // step 5
}

async function consistency(
  oldRoot: Uint8Array,
  newRoot: Uint8Array,
  proof: ConsistencyProof,
): Promise<boolean> {
  const { old_size: oldSize, new_size: newSize, path } = proof;
  if (!isHash32(oldRoot) || !isHash32(newRoot) || !isSize(oldSize) || !isSize(newSize)) {
    return false;
  }
  if (oldSize === 0 || oldSize > newSize || !isPath(path)) {
    return false;
  }
  if (oldSize === newSize) {
    return path.length === 0 && equal(oldRoot, newRoot);
  }
  // From here 0 < oldSize < newSize.
  const first = path[0];
  if (first === undefined) {
    return false; // step 1
  }
  // Step 2 prepends oldRoot when oldSize is a power of two. Instead of building a new
  // array, pick the starting hash and the rest of the path.
  const power = isPowerOfTwo(oldSize);
  const start = power ? oldRoot : first;
  const rest = power ? path : path.slice(1);
  let f = oldSize - 1; // step 3. oldSize >= 1, so no underflow
  let s = newSize - 1; // newSize > oldSize >= 1, so no underflow
  while (isOdd(f)) {
    // step 4
    f = half(f);
    s = half(s);
  }
  let fr = start; // step 5
  let sr = start;
  for (const c of rest) {
    // step 6
    if (s === 0) {
      return false; // 6a
    }
    if (isOdd(f) || f === s) {
      // 6b
      fr = await nodeHash(c, fr);
      sr = await nodeHash(c, sr);
      if (!isOdd(f)) {
        // 6b iii
        while (!isOdd(f) && f !== 0) {
          f = half(f);
          s = half(s);
        }
      }
    } else {
      sr = await nodeHash(sr, c);
    }
    f = half(f); // 6c
    s = half(s);
  }
  return equal(fr, oldRoot) && equal(sr, newRoot) && s === 0; // step 7
}
