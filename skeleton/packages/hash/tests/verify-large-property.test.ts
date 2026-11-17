// Property 7 as a seeded property test: huge identical-leaf trees verify.
//
// 256 seeded cases. Tree sizes come from {2^32 + 1, 2^40, 2^53 - 1}, from sizes
// near powers of two and from random sizes in [2, 2^53 - 1]. For each case the
// inclusion proof and the consistency proof are built from subtree sizes by
// tests/support/uniform.ts, must verify, and must fail after one flipped bit
// (random byte and bit) in the leaf, in a root, or in a random path hash.
// Sizes are drawn with safeInt (Math arithmetic), never with 32-bit operations.
// The seed and case index are in every assertion message.
import { describe, expect, it } from "vitest";
import { leafHash, verifyConsistency, verifyInclusion } from "../src/index.js";
import { int, mulberry32, pick, type Rng, safeInt } from "./support/prng.js";
import type { Hash } from "./support/reference.js";
import { uniformTree } from "./support/uniform.js";
import { utf8 } from "./support/vectors.js";

const SEED = 0x5eed0007;
const CASES = 256;
const MAX = Number.MAX_SAFE_INTEGER;
const FIXED_SIZES = [2 ** 32 + 1, 2 ** 40, MAX];

/** Where to flip one bit: byte, bit, and a unit-interval pick for a path entry. */
interface Flip {
  readonly byte: number;
  readonly bit: number;
  readonly pick: number;
}

interface Case {
  readonly index: number;
  readonly n: number;
  readonly m: number;
  readonly old: number;
  readonly inclusionFlips: readonly [Flip, Flip, Flip]; // leaf, root, path
  readonly consistencyFlips: readonly [Flip, Flip, Flip]; // old root, new root, path
}

function genFlip(rng: Rng): Flip {
  return { byte: int(rng, 0, 31), bit: int(rng, 0, 7), pick: rng() };
}

function genFlips(rng: Rng): readonly [Flip, Flip, Flip] {
  return [genFlip(rng), genFlip(rng), genFlip(rng)];
}

function nearPowerOfTwo(rng: Rng): number {
  return 2 ** int(rng, 2, 52) + pick(rng, [-2, -1, 0, 1, 2]);
}

function genSize(index: number, rng: Rng): number {
  const fixed = FIXED_SIZES[index];
  if (fixed !== undefined) {
    return fixed;
  }
  switch (int(rng, 0, 4)) {
    case 0:
      return pick(rng, FIXED_SIZES.slice(0, 2));
    case 1:
      return safeInt(rng, 2, MAX);
    case 2:
      return nearPowerOfTwo(rng);
    case 3:
      return pick(rng, [MAX, MAX - 1, 2 ** 52, 2 ** 52 + 1, 2 ** 32, 2 ** 32 - 1]);
    default:
      return safeInt(rng, 2, 2 ** 33);
  }
}

function genIndex(n: number, rng: Rng): number {
  return [0, Math.floor(n / 2), n - 1, safeInt(rng, 0, n - 1)][int(rng, 0, 3)] ?? 0;
}

function genOldSize(n: number, rng: Rng): number {
  const edge = [1, n, n - 1, Math.floor(n / 2)][int(rng, 0, 3)] ?? 1;
  return int(rng, 0, 2) === 0 ? edge : safeInt(rng, 1, n);
}

function genCases(): Case[] {
  const rng = mulberry32(SEED);
  return Array.from({ length: CASES }, (_, index) => {
    const n = genSize(index, rng);
    return {
      index,
      n,
      m: genIndex(n, rng),
      old: genOldSize(n, rng),
      inclusionFlips: genFlips(rng),
      consistencyFlips: genFlips(rng),
    };
  });
}

function flipAt(bytes: Hash, flip: Flip): Hash {
  const copy = new Uint8Array(bytes);
  copy[flip.byte] = (copy[flip.byte] ?? 0) ^ (1 << flip.bit);
  return copy;
}

function withPathFlip(path: readonly Hash[], flip: Flip): { path: Hash[]; at: number } {
  const at = Math.floor(flip.pick * path.length);
  return { path: path.map((entry, j) => (j === at ? flipAt(entry, flip) : entry)), at };
}

const L = await leafHash(utf8("uniform-leaf"));
const tree = uniformTree(L);

async function checkInclusion(c: Case): Promise<void> {
  const where = `seed ${SEED} case ${c.index}: index ${c.m} of ${c.n}`;
  const proof = await tree.inclusionProof(c.m, c.n);
  const root = await tree.rootOf(c.n);
  expect(proof.path.length, `path length, ${where}`).toBeLessThanOrEqual(65);
  expect(await verifyInclusion(L, proof, root), `valid inclusion, ${where}`).toBe(true);
  const [leafFlip, rootFlip, pathFlip] = c.inclusionFlips;
  expect(
    await verifyInclusion(flipAt(L, leafFlip), proof, root),
    `flipped leaf bit ${leafFlip.byte}.${leafFlip.bit}, ${where}`,
  ).toBe(false);
  expect(
    await verifyInclusion(L, proof, flipAt(root, rootFlip)),
    `flipped root bit ${rootFlip.byte}.${rootFlip.bit}, ${where}`,
  ).toBe(false);
  const flipped = withPathFlip(proof.path, pathFlip);
  expect(
    await verifyInclusion(L, { ...proof, path: flipped.path }, root),
    `flipped path hash ${flipped.at} bit ${pathFlip.byte}.${pathFlip.bit}, ${where}`,
  ).toBe(false);
}

async function checkConsistency(c: Case): Promise<void> {
  const where = `seed ${SEED} case ${c.index}: ${c.old} into ${c.n}`;
  const proof = await tree.consistencyProof(c.old, c.n);
  const oldRoot = await tree.rootOf(c.old);
  const newRoot = await tree.rootOf(c.n);
  expect(proof.path.length, `path length, ${where}`).toBeLessThanOrEqual(65);
  expect(await verifyConsistency(oldRoot, newRoot, proof), `valid consistency, ${where}`).toBe(
    true,
  );
  const [oldFlip, newFlip, pathFlip] = c.consistencyFlips;
  expect(
    await verifyConsistency(flipAt(oldRoot, oldFlip), newRoot, proof),
    `flipped old root bit ${oldFlip.byte}.${oldFlip.bit}, ${where}`,
  ).toBe(false);
  expect(
    await verifyConsistency(oldRoot, flipAt(newRoot, newFlip), proof),
    `flipped new root bit ${newFlip.byte}.${newFlip.bit}, ${where}`,
  ).toBe(false);
  if (proof.path.length > 0) {
    const flipped = withPathFlip(proof.path, pathFlip);
    expect(
      await verifyConsistency(oldRoot, newRoot, { ...proof, path: flipped.path }),
      `flipped path hash ${flipped.at} bit ${pathFlip.byte}.${pathFlip.bit}, ${where}`,
    ).toBe(false);
  }
  // A removed or an added path hash also fails (HTS-6.9).
  if (proof.path.length > 0) {
    const shorter = { ...proof, path: proof.path.slice(0, -1) };
    expect(
      await verifyConsistency(oldRoot, newRoot, shorter),
      `removed last path hash, ${where}`,
    ).toBe(false);
  }
  const longer = { ...proof, path: [...proof.path, L] };
  expect(await verifyConsistency(oldRoot, newRoot, longer), `added path hash, ${where}`).toBe(
    false,
  );
}

describe("the generator for Property 7", () => {
  const cases = genCases();

  it("draws 256 cases, the three fixed sizes and at least 50 distinct sizes", () => {
    expect(cases.length).toBe(CASES);
    const sizes = new Set(cases.map((c) => c.n));
    for (const fixed of FIXED_SIZES) {
      expect(sizes.has(fixed), `size ${fixed} is drawn`).toBe(true);
    }
    expect(sizes.size).toBeGreaterThanOrEqual(50);
  });

  it("keeps every size, index and old size inside its range", () => {
    for (const c of cases) {
      expect(Number.isSafeInteger(c.n) && c.n >= 2 && c.n <= MAX, `size, case ${c.index}`).toBe(
        true,
      );
      expect(Number.isSafeInteger(c.m) && c.m >= 0 && c.m < c.n, `index, case ${c.index}`).toBe(
        true,
      );
      expect(
        Number.isSafeInteger(c.old) && c.old >= 1 && c.old <= c.n,
        `old, case ${c.index}`,
      ).toBe(true);
    }
  });

  it("reaches sizes above 2^32 and old sizes below, and uses all low bits (no 32-bit truncation)", () => {
    expect(cases.some((c) => c.n > 2 ** 32)).toBe(true);
    expect(cases.some((c) => c.n < 2 ** 32)).toBe(true);
    expect(cases.some((c) => c.n > 2 ** 40 && c.n % 2 === 1)).toBe(true);
    expect(cases.some((c) => c.m > 2 ** 32 && c.m % 2 === 1)).toBe(true);
    expect(cases.some((c) => c.old === c.n)).toBe(true);
    expect(cases.some((c) => c.old === 1)).toBe(true);
  });

  it("safeInt draws values across the whole range up to 2^53 - 1", () => {
    const rng = mulberry32(SEED);
    const draws = Array.from({ length: 500 }, () => safeInt(rng, 0, MAX));
    expect(draws.every((d) => Number.isSafeInteger(d) && d >= 0 && d <= MAX)).toBe(true);
    expect(draws.some((d) => d > 2 ** 52)).toBe(true);
    expect(draws.some((d) => d < 2 ** 52)).toBe(true);
    expect(draws.some((d) => d % 2 === 1)).toBe(true);
    expect(draws.some((d) => d % 2 ** 21 !== 0)).toBe(true);
  });
});

// proves HTS-6
describe("Property 7: huge identical-leaf trees verify, and one flipped bit fails (256 seeded cases)", () => {
  const cases = genCases();

  it("inclusion proofs built from subtree sizes verify; any flipped bit fails", async () => {
    for (const c of cases) {
      await checkInclusion(c);
    }
  });

  it("consistency proofs built from subtree sizes verify; any flipped bit fails", async () => {
    for (const c of cases) {
      await checkConsistency(c);
    }
  });
});
