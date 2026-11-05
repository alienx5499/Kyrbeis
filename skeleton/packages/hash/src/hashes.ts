import { concat, isHash32 } from "./bytes.js";
import { sha256 } from "./sha256.js";

const LEAF_PREFIX = new Uint8Array([0x00]);
const NODE_PREFIX = new Uint8Array([0x01]);

/** SHA-256 of 0x00 followed by the input bytes. */
export function leafHash(input: Uint8Array): Promise<Uint8Array> {
  return sha256(concat(LEAF_PREFIX, input));
}

/** SHA-256 of 0x01, the left hash and the right hash. Rejects with `RangeError` unless both are 32 bytes. */
export async function nodeHash(left: Uint8Array, right: Uint8Array): Promise<Uint8Array> {
  if (!isHash32(left) || !isHash32(right)) {
    throw new RangeError("nodeHash expects two 32-byte hashes");
  }
  return sha256(concat(NODE_PREFIX, left, right));
}

/** SHA-256 of zero bytes, the root of an empty tree. */
export function emptyRoot(): Promise<Uint8Array> {
  return sha256(new Uint8Array(0));
}
