import { describe, expect, it } from "vitest";
import { emptyRoot, merkleRoot, nodeHash } from "../src/index.js";
import { bytes, int, mulberry32, type Rng } from "./support/prng.js";
import { bytesToHex, hexToBytes, vectors } from "./support/vectors.js";

const SEED = 0x4d524b35; // fixed: a failure repeats
const CASES = 256;
const MAX_LEAVES = 40;

/**
 * Independent model of the RFC 6962 / RFC 9162 section 2.1.2 root, written as
 * the iterative stack algorithm. It never splits a range at a power of two,
 * which is what src/merkle.ts does.
 *
 * After leaf number `total` (counting from 1) is pushed, the number of trailing
 * zero bits of `total` is the number of times the top two stack entries are
 * merged. Each stack entry then roots a perfect subtree whose size is one set
 * bit of `total`, largest first. The root folds the stack from the right.
 * Bit operations are fine here: n is at most 40.
 */
async function modelRoot(leaves: readonly Uint8Array[]): Promise<Uint8Array> {
  const stack: Uint8Array[] = [];
  for (let i = 0; i < leaves.length; i++) {
    stack.push(leaves[i] as Uint8Array);
    let total = i + 1;
    while ((total & 1) === 0) {
      const right = stack.pop();
      const left = stack.pop();
      if (left === undefined || right === undefined) {
        throw new Error("model: stack underflow while merging");
      }
      stack.push(await nodeHash(left, right));
      total >>= 1;
    }
  }
  let acc = stack.pop();
  if (acc === undefined) {
    return emptyRoot();
  }
  for (let left = stack.pop(); left !== undefined; left = stack.pop()) {
    acc = await nodeHash(left, acc);
  }
  return acc;
}

/** Leaf-list length for case `i`: 0..40 once each in order, then random. */
function lengthFor(i: number, rng: Rng): number {
  return i <= MAX_LEAVES ? i : int(rng, 0, MAX_LEAVES);
}

/** `n` random 32-byte hashes. */
function randomHashes(rng: Rng, n: number): Uint8Array[] {
  return Array.from({ length: n }, () => bytes(rng, 32));
}

describe("the stack model itself, against vectors.json (guards the model)", () => {
  for (let n = 1; n <= 7; n++) {
    it(`n = ${n}: model root equals the stated root`, async () => {
      const entry = vectors.merkle.roots.find((r) => r.tree_size === n);
      if (entry === undefined) {
        throw new Error(`vectors.json has no root for tree_size ${n}`);
      }
      const leaves = vectors.merkle.leaves.slice(0, n).map((l) => hexToBytes(l.leaf_hash));
      expect(bytesToHex(await modelRoot(leaves))).toBe(entry.root);
    });
  }
});

describe("case lengths cover the whole range", () => {
  it("lengths 0 and 40 are forced, and every length 0..40 occurs", () => {
    const rng = mulberry32(SEED);
    const seen = new Set<number>();
    for (let i = 0; i < CASES; i++) {
      seen.add(lengthFor(i, rng));
    }
    expect(seen.has(0)).toBe(true);
    expect(seen.has(MAX_LEAVES)).toBe(true);
    for (let n = 0; n <= MAX_LEAVES; n++) {
      expect(seen.has(n), `length ${n} missing`).toBe(true);
    }
    expect(Math.max(...seen)).toBe(MAX_LEAVES);
  });
});

describe("merkleRoot agrees with an independent model", () => {
  // proves HTS-5
  it(`matches the RFC 9162 stack algorithm for ${CASES} seeded lists of 0 to ${MAX_LEAVES} hashes`, async () => {
    const rng = mulberry32(SEED);
    for (let i = 0; i < CASES; i++) {
      const n = lengthFor(i, rng);
      const leaves = randomHashes(rng, n);
      const where = `seed ${SEED}, case ${i}, n = ${n}`;

      const actual = await merkleRoot(leaves);
      const expected = await modelRoot(leaves);
      expect(actual.length, `root length: ${where}`).toBe(32);
      expect(bytesToHex(actual), `root differs from model: ${where}`).toBe(bytesToHex(expected));

      if (n === 0) {
        expect(bytesToHex(actual), `empty list gives emptyRoot(): ${where}`).toBe(
          bytesToHex(await emptyRoot()),
        );
      }
      if (n === 1) {
        const only = leaves[0] as Uint8Array;
        expect(bytesToHex(actual), `one hash gives that hash: ${where}`).toBe(bytesToHex(only));
      }
    }
  });
});
