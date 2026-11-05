import { isHash32 } from "./bytes.js";
import { emptyRoot, nodeHash } from "./hashes.js";

/**
 * Root of the RFC 6962 tree over `leaves` (32-byte leaf hashes, in order).
 * Empty list gives `emptyRoot()`, one hash is returned unchanged.
 * Rejects with `RangeError` if any entry is not 32 bytes.
 */
export async function merkleRoot(leaves: readonly Uint8Array[]): Promise<Uint8Array> {
  for (const leaf of leaves) {
    if (!isHash32(leaf)) {
      throw new RangeError("merkleRoot expects 32-byte hashes");
    }
  }
  return rootOfRange(leaves, 0, leaves.length);
}

/** Root of `leaves[lo, hi)`, splitting at the largest power of two strictly below the size. */
async function rootOfRange(
  leaves: readonly Uint8Array[],
  lo: number,
  hi: number,
): Promise<Uint8Array> {
  const n = hi - lo;
  if (n === 0) {
    return emptyRoot();
  }
  if (n === 1) {
    const only = leaves[lo];
    if (only === undefined) {
      throw new RangeError("merkleRoot: missing leaf");
    }
    return only;
  }
  let k = 1;
  while (k * 2 < n) {
    k *= 2;
  }
  const left = await rootOfRange(leaves, lo, lo + k);
  const right = await rootOfRange(leaves, lo + k, hi);
  return nodeHash(left, right);
}
