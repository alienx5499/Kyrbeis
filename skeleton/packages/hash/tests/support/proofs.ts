// Shared fixtures and loosely typed verifier entry points for the malformed
// proof tests. The loose types let a test pass values that break the declared
// types on purpose (HTS-6.2: the verifiers must still answer false).
import { verifyConsistency, verifyInclusion } from "../../src/index.js";
import {
  consistencyCase,
  inclusionCase,
  makeLeaves,
  type ConsistencyCase,
  type Hash,
  type InclusionCase,
} from "./reference.js";

export const LEAVES: Hash[] = await makeLeaves(16);

/** Inclusion of leaf 3 in a tree of 7: a path of 3 hashes. */
export const INC: InclusionCase = await inclusionCase(LEAVES, 3, 7);

/** Consistency of 3 into 7 (old size not a power of two): a path of 4 hashes. */
export const CON: ConsistencyCase = await consistencyCase(LEAVES, 3, 7);

/** Consistency of 4 into 7 (old size a power of two): a path of 1 hash. */
export const CON_POW2: ConsistencyCase = await consistencyCase(LEAVES, 4, 7);

export const inclusion = verifyInclusion as (
  leaf: unknown,
  proof: unknown,
  root: unknown,
) => Promise<boolean>;

export const consistency = verifyConsistency as (
  oldRoot: unknown,
  newRoot: unknown,
  proof: unknown,
) => Promise<boolean>;

/** `n` bytes that are not all zero. */
export function bytesOfLength(n: number): Uint8Array {
  return new Uint8Array(n).fill(7);
}

/** A copy of `bytes` with bit 0 of byte 0 flipped. */
export function flipBit(bytes: Uint8Array): Uint8Array {
  const copy = new Uint8Array(bytes);
  copy[0] = (copy[0] ?? 0) ^ 1;
  return copy;
}

/** `n` valid-looking 32-byte hashes (distinct, none a real tree hash). */
export function fakePath(n: number): Uint8Array[] {
  return Array.from({ length: n }, (_, i) => new Uint8Array(32).fill(i % 251));
}

/** Path entry `i`, or a thrown error (noUncheckedIndexedAccess). */
export function pathEntry(path: readonly Uint8Array[], i: number): Uint8Array {
  const entry = path[i];
  if (entry === undefined) {
    throw new Error(`test helper: no path entry ${i}`);
  }
  return entry;
}

/** The path with entry `i` replaced. */
export function replaceEntry(
  path: readonly Uint8Array[],
  i: number,
  value: unknown,
): unknown[] {
  return path.map((entry, j) => (j === i ? value : entry));
}

/** Sizes and indices that are not safe integers, as numbers. */
export const NOT_SAFE_NUMBERS: readonly [string, number][] = [
  ["NaN", Number.NaN],
  ["Infinity", Number.POSITIVE_INFINITY],
  ["-Infinity", Number.NEGATIVE_INFINITY],
  ["1.5", 1.5],
  ["2**53", 2 ** 53],
  ["MAX_SAFE_INTEGER + 2", Number.MAX_SAFE_INTEGER + 2],
];

/** Sizes and indices that are not numbers at all. */
export const NOT_NUMBERS: readonly [string, unknown][] = [
  ['the string "7"', "7"],
  ["a bigint", 7n],
  ["null", null],
  ["undefined", undefined],
  ["an object", {}],
];

/** Values that cannot be a proof or a path. */
export const NOT_OBJECTS: readonly [string, unknown][] = [
  ["null", null],
  ["undefined", undefined],
  ["a number", 42],
  ["a string", "proof"],
];

/** Values that cannot be a path entry. */
export const NOT_HASHES: readonly [string, unknown][] = [
  ["a string", "00".repeat(32)],
  ["null", null],
  ["undefined", undefined],
  ["a number", 7],
  ["a plain object", {}],
];
