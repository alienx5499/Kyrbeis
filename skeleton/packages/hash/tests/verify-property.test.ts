// Property 5: valid proofs verify, and any single change makes the verifier
// return false. Proofs and roots come from the independent reference prover
// (support/reference.ts). Every (size, index) pair for sizes 1 to 64 and every
// (old size, new size) pair with old <= new <= 64 is covered; which byte and
// which bit change is drawn from a seeded generator, so a failure repeats.
import { describe, expect, it } from "vitest";
import { verifyConsistency, verifyInclusion } from "../src/index.js";
import { int, mulberry32, bytes, type Rng } from "./support/prng.js";
import {
  consistencyCase,
  inclusionCase,
  makeLeaves,
  type Hash,
} from "./support/reference.js";

// proves HTS-6

const SEED = 0x6d657231;
const MAX_SIZE = 64;
const LEAVES = await makeLeaves(MAX_SIZE);
const SLOW_MS = 120_000;

/** One verifier call with the answer it must give. */
interface Check {
  what: string;
  expected: boolean;
  run: () => Promise<boolean>;
}

/** Seed for one case, so the case can be replayed alone. */
function caseSeed(kind: number, a: number, b: number): number {
  return (SEED ^ Math.imul(a, 73856093) ^ Math.imul(b, 19349663) ^ kind) >>> 0;
}

/** A copy of `h` with one seeded bit at one seeded byte flipped. */
function flipRandomBit(rng: Rng, h: Hash): Hash {
  const out = new Uint8Array(h);
  const pos = int(rng, 0, out.length - 1);
  out[pos] = (out[pos] ?? 0) ^ (1 << int(rng, 0, 7));
  return out;
}

/** The path with entry `i` replaced by a one-bit change of itself. */
function flipEntry(rng: Rng, path: readonly Hash[], i: number): Hash[] {
  return path.map((h, j) => (j === i ? flipRandomBit(rng, h) : h));
}

/** The path with entry `i` removed. */
function dropEntry(path: readonly Hash[], i: number): Hash[] {
  return path.filter((_, j) => j !== i);
}

/** Runs all checks together and returns the ones that gave the wrong answer. */
async function failures(checks: readonly Check[], where: string): Promise<string[]> {
  const got = await Promise.all(checks.map((c) => c.run()));
  const wrong: string[] = [];
  checks.forEach((c, i) => {
    if (got[i] !== c.expected) {
      wrong.push(`${where}: ${c.what}: expected ${c.expected}, got ${got[i]}`);
    }
  });
  return wrong;
}

/** The valid proof plus every single change of an inclusion case. */
async function inclusionChecks(size: number, index: number): Promise<{
  checks: Check[];
  where: string;
}> {
  const seed = caseSeed(1, size, index);
  const rng = mulberry32(seed);
  const where = `inclusion size=${size} index=${index} seed=${seed}`;
  const { leaf, proof, root } = await inclusionCase(LEAVES, index, size);
  const path = proof.path;
  const checks: Check[] = [
    { what: "valid proof", expected: true, run: () => verifyInclusion(leaf, proof, root) },
    {
      what: "leaf changed by one bit",
      expected: false,
      run: () => verifyInclusion(flipRandomBit(rng, leaf), proof, root),
    },
    {
      what: "root changed by one bit",
      expected: false,
      run: () => verifyInclusion(leaf, proof, flipRandomBit(rng, root)),
    },
    {
      what: "one hash added at the end",
      expected: false,
      run: () => verifyInclusion(leaf, { ...proof, path: [...path, bytes(rng, 32)] }, root),
    },
    {
      what: "one hash added at the front",
      expected: false,
      run: () => verifyInclusion(leaf, { ...proof, path: [bytes(rng, 32), ...path] }, root),
    },
  ];
  for (let i = 0; i < path.length; i++) {
    const flipped = flipEntry(rng, path, i);
    checks.push({
      what: `path hash ${i} changed by one bit`,
      expected: false,
      run: () => verifyInclusion(leaf, { ...proof, path: flipped }, root),
    });
    checks.push({
      what: `path hash ${i} removed`,
      expected: false,
      run: () => verifyInclusion(leaf, { ...proof, path: dropEntry(path, i) }, root),
    });
  }
  return { checks, where };
}

/** The valid proof plus every single change of a consistency case. */
async function consistencyChecks(oldSize: number, newSize: number): Promise<{
  checks: Check[];
  where: string;
}> {
  const seed = caseSeed(2, oldSize, newSize);
  const rng = mulberry32(seed);
  const where = `consistency old=${oldSize} new=${newSize} seed=${seed}`;
  const { oldRoot, newRoot, proof } = await consistencyCase(LEAVES, oldSize, newSize);
  const path = proof.path;
  const checks: Check[] = [
    {
      what: "valid proof",
      expected: true,
      run: () => verifyConsistency(oldRoot, newRoot, proof),
    },
    {
      what: "old root changed by one bit",
      expected: false,
      run: () => verifyConsistency(flipRandomBit(rng, oldRoot), newRoot, proof),
    },
    {
      what: "new root changed by one bit",
      expected: false,
      run: () => verifyConsistency(oldRoot, flipRandomBit(rng, newRoot), proof),
    },
    {
      what: "one hash added at the end",
      expected: false,
      run: () =>
        verifyConsistency(oldRoot, newRoot, { ...proof, path: [...path, bytes(rng, 32)] }),
    },
    {
      what: "one hash added at the front",
      expected: false,
      run: () =>
        verifyConsistency(oldRoot, newRoot, { ...proof, path: [bytes(rng, 32), ...path] }),
    },
  ];
  for (let i = 0; i < path.length; i++) {
    const flipped = flipEntry(rng, path, i);
    checks.push({
      what: `path hash ${i} changed by one bit`,
      expected: false,
      run: () => verifyConsistency(oldRoot, newRoot, { ...proof, path: flipped }),
    });
    checks.push({
      what: `path hash ${i} removed`,
      expected: false,
      run: () =>
        verifyConsistency(oldRoot, newRoot, { ...proof, path: dropEntry(path, i) }),
    });
  }
  return { checks, where };
}

describe("Property 5, inclusion: valid proofs verify, any single change fails", () => {
  for (let size = 1; size <= MAX_SIZE; size++) {
    it(`every leaf of a tree of ${size} (seed base ${SEED})`, { timeout: SLOW_MS }, async () => {
      let total = 0;
      const wrong: string[] = [];
      for (let index = 0; index < size; index++) {
        const { checks, where } = await inclusionChecks(size, index);
        total += checks.length;
        wrong.push(...(await failures(checks, where)));
      }
      expect(wrong).toEqual([]);
      // Each leaf has at least the valid check and four single changes.
      expect(total).toBeGreaterThanOrEqual(size * 5);
    });
  }
});

describe("Property 5, consistency: valid proofs verify, any single change fails", () => {
  for (let newSize = 1; newSize <= MAX_SIZE; newSize++) {
    it(`every old size up to a new size of ${newSize} (seed base ${SEED})`, { timeout: SLOW_MS }, async () => {
      let total = 0;
      const wrong: string[] = [];
      for (let oldSize = 1; oldSize <= newSize; oldSize++) {
        const { checks, where } = await consistencyChecks(oldSize, newSize);
        total += checks.length;
        wrong.push(...(await failures(checks, where)));
      }
      expect(wrong).toEqual([]);
      expect(total).toBeGreaterThanOrEqual(newSize * 5);
    });
  }

  it("equal sizes have an empty path, and adding a hash still fails (HTS-6.7)", async () => {
    for (const size of [1, 2, 5, 8, 33, 64]) {
      const { checks, where } = await consistencyChecks(size, size);
      const c = await consistencyCase(LEAVES, size, size);
      expect(c.proof.path, where).toHaveLength(0);
      expect(
        checks.filter((k) => k.what.startsWith("one hash added")),
        where,
      ).toHaveLength(2);
      expect(await failures(checks, where)).toEqual([]);
    }
  });
});
