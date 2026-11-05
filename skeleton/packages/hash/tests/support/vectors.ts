// Typed, read-only view of skeleton/vectors/vectors.json (design T2).
// The tests own the tiny hex and UTF-8 helpers below, so a bug in src
// cannot hide a bug in the tests.
import raw from "../../../../vectors/vectors.json" with { type: "json" };

export type VectorJson =
  | null
  | boolean
  | number
  | string
  | readonly VectorJson[]
  | { readonly [key: string]: VectorJson };

export interface VectorMeta {
  readonly actor: string;
  readonly reason: string | null;
  readonly at: string;
}

export interface VectorPreimage {
  readonly v: number;
  readonly ledger: string;
  readonly seq: number;
  readonly block_height: number;
  readonly table: string;
  readonly document_id: string;
  readonly version: number;
  readonly op: "put" | "delete";
  readonly meta: VectorMeta;
  readonly data: VectorJson;
}

export interface LeafTest {
  readonly name: string;
  readonly preimage: VectorPreimage;
  readonly canonical: string;
  /** 64 lowercase hex characters. */
  readonly expected_hash: string;
}

export interface NodeTest {
  readonly left_hash: string;
  readonly right_hash: string;
  readonly expected_hash: string;
}

export interface RejectTest {
  readonly name: string;
  readonly preimage: VectorPreimage;
  readonly expected_error: string;
}

export interface MerkleLeaf {
  readonly input: string;
  readonly leaf_hash: string;
}

export interface MerkleRoot {
  readonly tree_size: number;
  readonly root: string;
}

export interface InclusionVector {
  readonly leaf_index: number;
  readonly tree_size: number;
  readonly path: readonly string[];
  readonly root: string;
}

export interface ConsistencyVector {
  readonly old_size: number;
  readonly new_size: number;
  readonly path: readonly string[];
  readonly old_root: string;
  readonly new_root: string;
}

export interface MerkleVectors {
  readonly leaves: readonly MerkleLeaf[];
  readonly roots: readonly MerkleRoot[];
  readonly inclusion_proofs: readonly InclusionVector[];
  readonly consistency_proofs: readonly ConsistencyVector[];
}

export interface Vectors {
  readonly merkle: MerkleVectors;
  readonly leaf_tests: readonly LeafTest[];
  readonly node_test: NodeTest;
  /** 64 lowercase hex characters: SHA-256 of zero bytes. */
  readonly empty_root: string;
  readonly reject_tests: readonly RejectTest[];
}

// The JSON import is inferred loosely (op is `string`), so one cast narrows it
// to the shape documented above.
export const vectors = raw as unknown as Vectors;

const HEX_PAIR = /^(?:[0-9a-f]{2})*$/;

/** Test-only hex decoder for lowercase vector strings. Not the package's `fromHex`. */
export function hexToBytes(hex: string): Uint8Array {
  if (!HEX_PAIR.test(hex)) {
    throw new Error(`test helper: not lowercase even-length hex: ${hex}`);
  }
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) {
    out[i] = Number.parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  }
  return out;
}

/** Test-only lowercase hex encoder. Not the package's `toHex`. */
export function bytesToHex(bytes: Uint8Array): string {
  let out = "";
  for (const b of bytes) {
    out += (b < 16 ? "0" : "") + b.toString(16);
  }
  return out;
}

/** UTF-8 bytes of a string. */
export function utf8(s: string): Uint8Array {
  return new TextEncoder().encode(s);
}
