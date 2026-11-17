// Seeded property tests of the verifiers (design: Property 6, "Verifiers are total").
//
// Every case must resolve to a boolean, never reject or throw (HTS-6.2). The expected
// value is derived from the rules, not from the implementation:
//  - a size rule of HTS-6.3 to 6.6 broken: false;
//  - random hashes with valid sizes: false, because a random 32-byte path cannot be
//    a valid proof unless SHA-256 is broken;
//  - the one true case, equal sizes with an empty path and equal roots (HTS-6.7),
//    has its own dedicated tests.

import { describe, expect, it } from "vitest";
import { verifyConsistency, verifyInclusion } from "../src/index.js";
import { expectFalse, outcome } from "./support/outcome.js";
import { bytes, int, mulberry32, pick, type Rng, safeInt } from "./support/prng.js";
import { bytesOfLength, fakePath, flipBit } from "./support/proofs.js";

const CASES = 256;
const MAX_SIZE = 2 ** 53 - 1;
const MAX_PATH_LEN = 65; // HTS-6.6
const EDGE_SIZES: readonly number[] = [
  0,
  1,
  2,
  2 ** 32 - 1,
  2 ** 32 + 1,
  MAX_SIZE,
  Number.NaN,
  -1,
  1.5,
];

// ---- generators -------------------------------------------------------------------

function genSize(rng: Rng): number {
  return rng() < 0.5 ? pick(rng, EDGE_SIZES) : safeInt(rng, 0, MAX_SIZE);
}

/** An index: an edge value, a value at or near `size`, or a valid index below it. */
function genIndex(rng: Rng, size: number): number {
  const r = rng();
  if (r < 0.4) return pick(rng, EDGE_SIZES);
  if (r < 0.5) return size;
  if (r < 0.6) return size - 1;
  if (r < 0.7) return size + 1;
  if (Number.isSafeInteger(size) && size > 0) return safeInt(rng, 0, size - 1);
  return safeInt(rng, 0, MAX_SIZE);
}

/** 32 bytes half the time, otherwise 0 to 40 bytes. */
function genHash(rng: Rng): Uint8Array {
  return bytes(rng, rng() < 0.5 ? 32 : int(rng, 0, 40));
}

/** Length biased to 60-70 so the cap of 65 is hit; whole paths of 32-byte hashes half the time. */
function genPath(rng: Rng): Uint8Array[] {
  const length = rng() < 0.5 ? int(rng, 60, 70) : int(rng, 0, 1000);
  const all32 = rng() < 0.5;
  return Array.from({ length }, () => (all32 ? bytes(rng, 32) : genHash(rng)));
}

// ---- expectations from the rules --------------------------------------------------

const isSize = (x: number): boolean => Number.isSafeInteger(x) && x >= 0;
const anyBadHash = (hashes: readonly Uint8Array[]): boolean => hashes.some((h) => h.length !== 32);

function inclusionReasons(
  leaf: Uint8Array,
  root: Uint8Array,
  index: number,
  size: number,
  path: Uint8Array[],
): string[] {
  const reasons: string[] = [];
  if (!isSize(size)) reasons.push("tree_size not a safe size");
  if (!isSize(index)) reasons.push("leaf_index not a safe size");
  if (size === 0) reasons.push("tree_size 0");
  if (index >= size) reasons.push("leaf_index at or above tree_size");
  if (path.length > MAX_PATH_LEN) reasons.push("path over 65");
  if (anyBadHash([leaf, root, ...path])) reasons.push("hash not 32 bytes");
  return reasons.length > 0 ? reasons : ["random hashes"];
}

function consistencyReasons(
  oldRoot: Uint8Array,
  newRoot: Uint8Array,
  oldSize: number,
  newSize: number,
  path: Uint8Array[],
): string[] {
  const reasons: string[] = [];
  if (!isSize(oldSize) || !isSize(newSize)) reasons.push("size not a safe size");
  if (oldSize === 0) reasons.push("old_size 0");
  if (oldSize > newSize) reasons.push("old_size above new_size");
  if (path.length > MAX_PATH_LEN) reasons.push("path over 65");
  if (anyBadHash([oldRoot, newRoot, ...path])) reasons.push("hash not 32 bytes");
  return reasons.length > 0 ? reasons : ["random hashes"];
}

/** Rules the main block must exercise at least once, for each verifier. */
const INCLUSION_RULES = [
  "tree_size not a safe size",
  "leaf_index not a safe size",
  "tree_size 0",
  "leaf_index at or above tree_size",
  "path over 65",
  "hash not 32 bytes",
];
const CONSISTENCY_RULES = [
  "size not a safe size",
  "old_size 0",
  "old_size above new_size",
  "path over 65",
  "hash not 32 bytes",
];

function expectCovered(counts: Map<string, number>, rules: readonly string[], seed: number): void {
  for (const rule of rules) {
    expect(counts.get(rule) ?? 0, `seed=${seed}: no case exercised "${rule}"`).toBeGreaterThan(0);
  }
}

// ---- Property 6 -------------------------------------------------------------------

describe("Property 6: verifyInclusion is total", () => {
  const SEED = 0x696e6331;

  // proves HTS-6
  it(`resolves to false for ${CASES} fuzzed inputs, none throwing`, async () => {
    const rng = mulberry32(SEED);
    const counts = new Map<string, number>();
    for (let i = 0; i < CASES; i++) {
      const size = genSize(rng);
      const index = genIndex(rng, size);
      const leaf = genHash(rng);
      const root = genHash(rng);
      const path = genPath(rng);
      const reasons = inclusionReasons(leaf, root, index, size, path);
      for (const r of reasons) counts.set(r, (counts.get(r) ?? 0) + 1);
      const where = `seed=${SEED} case=${i} tree_size=${size} leaf_index=${index} path_len=${path.length} reasons=[${reasons}]`;
      const result = await outcome(() =>
        verifyInclusion(leaf, { leaf_index: index, tree_size: size, path }, root),
      );
      expectFalse(result, where);
    }
    expectCovered(counts, INCLUSION_RULES, SEED);
  });

  // proves HTS-6
  it(`resolves to false for ${CASES} small trees with 32-byte random hashes (hashing loop reached)`, async () => {
    const rng = mulberry32(SEED + 1);
    for (let i = 0; i < CASES; i++) {
      const size = int(rng, 1, 64);
      const index = int(rng, 0, size - 1);
      const path = Array.from({ length: int(rng, 0, 8) }, () => bytes(rng, 32));
      const where = `seed=${SEED + 1} case=${i} tree_size=${size} leaf_index=${index} path_len=${path.length}`;
      const result = await outcome(() =>
        verifyInclusion(
          bytes(rng, 32),
          { leaf_index: index, tree_size: size, path },
          bytes(rng, 32),
        ),
      );
      expectFalse(result, where);
    }
  });
});

describe("Property 6: verifyConsistency is total", () => {
  const SEED = 0x636f6e31;

  // proves HTS-6
  it(`resolves to false for ${CASES} fuzzed inputs, none throwing`, async () => {
    const rng = mulberry32(SEED);
    const counts = new Map<string, number>();
    for (let i = 0; i < CASES; i++) {
      const oldSize = genSize(rng);
      const newSize = rng() < 0.3 ? oldSize : genSize(rng);
      const oldRoot = genHash(rng);
      const newRoot = genHash(rng);
      const path = genPath(rng);
      const reasons = consistencyReasons(oldRoot, newRoot, oldSize, newSize, path);
      for (const r of reasons) counts.set(r, (counts.get(r) ?? 0) + 1);
      const where = `seed=${SEED} case=${i} old_size=${oldSize} new_size=${newSize} path_len=${path.length} reasons=[${reasons}]`;
      const result = await outcome(() =>
        verifyConsistency(oldRoot, newRoot, { old_size: oldSize, new_size: newSize, path }),
      );
      expectFalse(result, where);
    }
    expectCovered(counts, CONSISTENCY_RULES, SEED);
  });

  // proves HTS-6
  it(`resolves to false for ${CASES} small trees with 32-byte random hashes (hashing loop reached)`, async () => {
    const rng = mulberry32(SEED + 1);
    for (let i = 0; i < CASES; i++) {
      const oldSize = int(rng, 1, 63);
      const newSize = int(rng, oldSize + 1, 64);
      const path = Array.from({ length: int(rng, 0, 8) }, () => bytes(rng, 32));
      const where = `seed=${SEED + 1} case=${i} old_size=${oldSize} new_size=${newSize} path_len=${path.length}`;
      const result = await outcome(() =>
        verifyConsistency(bytes(rng, 32), bytes(rng, 32), {
          old_size: oldSize,
          new_size: newSize,
          path,
        }),
      );
      expectFalse(result, where);
    }
  });

  // proves HTS-6
  it("with equal sizes, is true only for an empty path and equal roots (HTS-6.7)", async () => {
    const SIZE_SEED = SEED + 2;
    const rng = mulberry32(SIZE_SEED);
    const sizes = [1, 2, 7, 2 ** 32 + 1, MAX_SIZE];
    for (let i = 0; i < CASES; i++) {
      const size = pick(rng, sizes);
      const root = bytes(rng, 32);
      const where = `seed=${SIZE_SEED} case=${i} size=${size}`;
      const proof = (path: Uint8Array[]) => ({ old_size: size, new_size: size, path });
      const same = await outcome(() => verifyConsistency(root, new Uint8Array(root), proof([])));
      expect(same, `equal roots, empty path, ${where}`).toBe(true);
      const other = await outcome(() => verifyConsistency(root, flipBit(root), proof([])));
      expectFalse(other, `different roots, empty path, ${where}`);
      const extra = await outcome(() =>
        verifyConsistency(root, new Uint8Array(root), proof([bytes(rng, 32)])),
      );
      expectFalse(extra, `equal roots, one path hash, ${where}`);
    }
  });
});

// ---- every pair of edge sizes -----------------------------------------------------

describe("edge sizes, every pair", () => {
  const leaf = bytesOfLength(32);
  const other = flipBit(leaf);

  // proves HTS-6
  it("verifyInclusion is false for every pair of edge sizes and indices", async () => {
    for (const size of EDGE_SIZES) {
      for (const index of EDGE_SIZES) {
        for (const path of [[], fakePath(1)]) {
          const result = await outcome(() =>
            verifyInclusion(leaf, { leaf_index: index, tree_size: size, path }, other),
          );
          expectFalse(result, `tree_size=${size} leaf_index=${index} path_len=${path.length}`);
        }
      }
    }
  });

  // proves HTS-6
  it("verifyConsistency is false for every pair of edge sizes", async () => {
    for (const oldSize of EDGE_SIZES) {
      for (const newSize of EDGE_SIZES) {
        for (const path of [[], fakePath(1)]) {
          const result = await outcome(() =>
            verifyConsistency(leaf, other, { old_size: oldSize, new_size: newSize, path }),
          );
          expectFalse(result, `old_size=${oldSize} new_size=${newSize} path_len=${path.length}`);
        }
      }
    }
  });
});
