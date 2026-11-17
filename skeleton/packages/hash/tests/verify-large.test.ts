// HTS-8.4 and HTS-6.8: proofs over trees of identical leaves at sizes above
// 2^32, built from subtree sizes by tests/support/uniform.ts.
//
// Property 7: for sizes 2^32 + 1 and 2^40 and the indices 0, floor(n/2) and
// n - 1, the proof built from subtree sizes verifies, and one flipped bit fails.
//
// Part (a) first checks uniform.ts against the real-leaf prover in reference.ts
// for every n up to 64, so a bug in the helper cannot hide behind the verifier.
//
// Wrong-index note: with identical leaves, two indices can share one valid
// path (in a balanced tree every index does). So a wrong index is expected to
// fail exactly when the canonical path of that index differs from the path
// supplied. If the paths are equal the proof is valid for the new index too;
// if they differ, the nodeHash inputs differ at some level and only a SHA-256
// collision could give the same root.
import { describe, expect, it } from "vitest";
import { emptyRoot, leafHash, toHex, verifyConsistency, verifyInclusion } from "../src/index.js";
import { flipBit, pathEntry } from "./support/proofs.js";
import {
  type Hash,
  mth,
  consistencyPath as refConsistencyPath,
  inclusionPath as refInclusionPath,
} from "./support/reference.js";
import { uniformTree } from "./support/uniform.js";
import { utf8 } from "./support/vectors.js";

const L = await leafHash(utf8("uniform-leaf"));
const tree = uniformTree(L);
const hexes = (path: readonly Hash[]): string[] => path.map(toHex);

// ---- (a) uniform.ts against reference.ts, n = 1 to 64 ----------------------

describe("uniform.ts agrees with reference.ts (HTS-8.4 helper check)", () => {
  it("rootOf(0) is the empty root and rootOf(1) is the leaf", async () => {
    expect(toHex(await tree.rootOf(0))).toBe(toHex(await emptyRoot()));
    expect(toHex(await tree.rootOf(1))).toBe(toHex(L));
  });

  it.each(Array.from({ length: 64 }, (_, i) => i + 1))(
    "n = %i: root, every inclusion path and every consistency path match",
    async (n) => {
      const leaves = Array.from({ length: n }, () => L);
      expect(toHex(await tree.rootOf(n)), `root of ${n}`).toBe(toHex(await mth(leaves)));
      for (let m = 0; m < n; m++) {
        expect(hexes(await tree.inclusionPath(m, n)), `inclusion path index ${m} of ${n}`).toEqual(
          hexes(await refInclusionPath(m, leaves)),
        );
      }
      for (let old = 1; old <= n; old++) {
        expect(
          hexes(await tree.consistencyPath(old, n)),
          `consistency path ${old} into ${n}`,
        ).toEqual(hexes(await refConsistencyPath(old, leaves)));
      }
    },
  );
});

// ---- helpers for (b) and (c) ------------------------------------------------

const HUGE_SIZES = [2 ** 32 + 1, 2 ** 40];

function indicesOf(n: number): number[] {
  return [...new Set([0, Math.floor(n / 2), n - 1])];
}

function oldSizesOf(n: number): number[] {
  const olds = [1, 2, 2 ** 32, 2 ** 32 + 1, Math.floor(n / 2), n - 1, n];
  return [...new Set(olds.filter((o) => o >= 1 && o <= n))];
}

function withEntryFlipped(path: readonly Hash[], i: number): Hash[] {
  return path.map((entry, j) => (j === i ? flipBit(entry) : entry));
}

/** The inclusion proof passes, and every one-bit change makes it fail. */
async function expectInclusionHolds(index: number, n: number): Promise<void> {
  const where = `index ${index} of ${n}`;
  const proof = await tree.inclusionProof(index, n);
  const root = await tree.rootOf(n);
  expect(await verifyInclusion(L, proof, root), `valid ${where}`).toBe(true);
  expect(await verifyInclusion(flipBit(L), proof, root), `flipped leaf ${where}`).toBe(false);
  expect(await verifyInclusion(L, proof, flipBit(root)), `flipped root ${where}`).toBe(false);
  for (let i = 0; i < proof.path.length; i++) {
    const bad = { ...proof, path: withEntryFlipped(proof.path, i) };
    expect(await verifyInclusion(L, bad, root), `flipped path hash ${i}, ${where}`).toBe(false);
  }
}

/** The consistency proof passes, and every one-bit change makes it fail. */
async function expectConsistencyHolds(old: number, n: number): Promise<void> {
  const where = `${old} into ${n}`;
  const proof = await tree.consistencyProof(old, n);
  const oldRoot = await tree.rootOf(old);
  const newRoot = await tree.rootOf(n);
  expect(await verifyConsistency(oldRoot, newRoot, proof), `valid ${where}`).toBe(true);
  expect(
    await verifyConsistency(flipBit(oldRoot), newRoot, proof),
    `flipped old root ${where}`,
  ).toBe(false);
  expect(
    await verifyConsistency(oldRoot, flipBit(newRoot), proof),
    `flipped new root ${where}`,
  ).toBe(false);
  for (let i = 0; i < proof.path.length; i++) {
    const bad = { ...proof, path: withEntryFlipped(proof.path, i) };
    expect(await verifyConsistency(oldRoot, newRoot, bad), `flipped path hash ${i}, ${where}`).toBe(
      false,
    );
  }
}

// ---- (b) and (c) sizes above 2^32 -------------------------------------------

// proves HTS-6
describe("Property 7: huge identical-leaf trees verify (HTS-8.4, HTS-6.8)", () => {
  for (const n of HUGE_SIZES) {
    describe(`tree size ${n}`, () => {
      it.each(indicesOf(n))("inclusion at index %i verifies; one flipped bit fails", async (m) => {
        await expectInclusionHolds(m, n);
      });

      it.each(oldSizesOf(n))(
        "consistency from old size %i verifies; one flipped bit fails",
        async (old) => {
          await expectConsistencyHolds(old, n);
        },
      );

      it("the proof path lengths stay within the cap of 65", async () => {
        for (const m of indicesOf(n)) {
          expect((await tree.inclusionPath(m, n)).length).toBeLessThanOrEqual(65);
        }
        for (const old of oldSizesOf(n)) {
          expect((await tree.consistencyPath(old, n)).length).toBeLessThanOrEqual(65);
        }
      });

      it("a wrong index passes only when its canonical path equals the one supplied", async () => {
        for (const m of indicesOf(n)) {
          const wrong = m + 1;
          if (wrong >= n) {
            continue;
          }
          const proof = await tree.inclusionProof(m, n);
          const root = await tree.rootOf(n);
          const claimed = { ...proof, leaf_index: wrong };
          const canonical = await tree.inclusionPath(wrong, n);
          const samePath = JSON.stringify(hexes(canonical)) === JSON.stringify(hexes(proof.path));
          expect(
            await verifyInclusion(L, claimed, root),
            `index ${m} path claimed for index ${wrong} of ${n}`,
          ).toBe(samePath);
        }
      });
    });
  }

  it("a path built for index 0 fails for the last index of an unbalanced tree, and fits 2^32 - 1", async () => {
    const n = 2 ** 32 + 1;
    const proof = await tree.inclusionProof(0, n);
    const root = await tree.rootOf(n);
    expect(await verifyInclusion(L, { ...proof, leaf_index: n - 1 }, root)).toBe(false);
    // In a tree of identical leaves, every index below 2^32 has the same path (sibling
    // sizes 1, 2, ..., 2^31, then 1), so index 0's path is a valid proof for 2^32 - 1.
    expect(await verifyInclusion(L, { ...proof, leaf_index: 2 ** 32 - 1 }, root)).toBe(true);
    // The path of the last leaf (one hash) does not fit index 0.
    const last = await tree.inclusionProof(n - 1, n);
    expect(await verifyInclusion(L, { ...last, leaf_index: 0 }, root)).toBe(false);
  });

  it("an inclusion proof for one huge size fails against the root of another", async () => {
    const proof = await tree.inclusionProof(0, 2 ** 32 + 1);
    expect(await verifyInclusion(L, proof, await tree.rootOf(2 ** 40))).toBe(false);
  });
});

// ---- sizes around 2^32 and at 2^53 - 1 --------------------------------------

describe("sizes around 2^32 and at 2^53 - 1 (HTS-6.8)", () => {
  const SIZES: [string, number][] = [
    ["2**32 - 1", 2 ** 32 - 1],
    ["2**32", 2 ** 32],
    ["2**32 + 1", 2 ** 32 + 1],
    ["2**53 - 1", Number.MAX_SAFE_INTEGER],
  ];

  it.each(SIZES)("size %s: inclusion at index 0 and n - 1 verifies", async (_name, n) => {
    await expectInclusionHolds(0, n);
    await expectInclusionHolds(n - 1, n);
  });

  it.each(SIZES)("size %s: consistency from 1, floor(n/2) and n - 1 verifies", async (_name, n) => {
    for (const old of new Set([1, Math.floor(n / 2), n - 1, n])) {
      await expectConsistencyHolds(old, n);
    }
  });

  it("size 2**53 - 1 has the expected path length at the last index", async () => {
    const n = Number.MAX_SAFE_INTEGER;
    // The split point of 2^53 - 1 is 2^52, and the last leaf lies in the right part,
    // so the final path entry (the top level) is the root of the left 2^52 leaves.
    const path = await tree.inclusionPath(n - 1, n);
    expect(path.length).toBeGreaterThan(0);
    expect(toHex(pathEntry(path, path.length - 1))).toBe(toHex(await tree.rootOf(2 ** 52)));
  });
});
