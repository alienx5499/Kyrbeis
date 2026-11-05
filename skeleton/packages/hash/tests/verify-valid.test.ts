// Example tests for valid proofs. The proofs and roots come from the
// independent reference prover (support/reference.ts), not from src.
// The generated, mutation-based property is a separate sub-task (4.2).
import { describe, expect, it } from "vitest";
import { verifyConsistency, verifyInclusion } from "../src/index.js";
import {
  consistencyCase,
  inclusionCase,
  makeLeaves,
  mth,
  type Hash,
} from "./support/reference.js";
import { bytesToHex } from "./support/vectors.js";

const MAX_SIZE = 16;
const LEAVES = await makeLeaves(MAX_SIZE);

describe("reference prover agrees with the RFC 6962 shapes", () => {
  it("builds the audit path of leaf 0 in a tree of 3 as leaf 1 then leaf 2", async () => {
    const c = await inclusionCase(LEAVES, 0, 3);
    const [a, b] = c.proof.path;
    expect(c.proof.path).toHaveLength(2);
    expect(bytesToHex(a as Hash)).toBe(bytesToHex(LEAVES[1] as Hash));
    expect(bytesToHex(b as Hash)).toBe(bytesToHex(LEAVES[2] as Hash));
  });

  it("builds an empty consistency path for equal sizes", async () => {
    const c = await consistencyCase(LEAVES, 6, 6);
    expect(c.proof.path).toHaveLength(0);
    expect(bytesToHex(c.oldRoot)).toBe(bytesToHex(c.newRoot));
  });

  it("uses the root of the first n leaves as the tree root", async () => {
    const c = await inclusionCase(LEAVES, 0, 5);
    expect(bytesToHex(c.root)).toBe(bytesToHex(await mth(LEAVES.slice(0, 5))));
  });
});

describe("verifyInclusion: valid proofs (HTS-6.1)", () => {
  for (let size = 1; size <= MAX_SIZE; size++) {
    it(`every leaf of a tree of ${size} verifies`, async () => {
      for (let index = 0; index < size; index++) {
        const c = await inclusionCase(LEAVES, index, size);
        const ok = await verifyInclusion(c.leaf, c.proof, c.root);
        expect(ok, `leaf ${index} of ${size}`).toBe(true);
      }
    });
  }

  it("a tree of 1 has an empty path and the leaf is the root", async () => {
    const c = await inclusionCase(LEAVES, 0, 1);
    expect(c.proof.path).toHaveLength(0);
    expect(bytesToHex(c.leaf)).toBe(bytesToHex(c.root));
    await expect(verifyInclusion(c.leaf, c.proof, c.root)).resolves.toBe(true);
  });

  it("the proof of one leaf does not verify another leaf", async () => {
    const c = await inclusionCase(LEAVES, 3, 7);
    const other = LEAVES[4] as Hash;
    await expect(verifyInclusion(other, c.proof, c.root)).resolves.toBe(false);
  });

  it("the proof does not verify with the index changed", async () => {
    const c = await inclusionCase(LEAVES, 3, 7);
    const moved = { ...c.proof, leaf_index: 2 };
    await expect(verifyInclusion(c.leaf, moved, c.root)).resolves.toBe(false);
  });
});

describe("verifyInclusion: RFC 6962 examples", () => {
  it("leaf 2 of the 3-leaf tree has a path of 1 hash", async () => {
    const c = await inclusionCase(LEAVES, 2, 3);
    expect(c.proof.path).toHaveLength(1);
    await expect(verifyInclusion(c.leaf, c.proof, c.root)).resolves.toBe(true);
  });

  it("leaf 3 of the 7-leaf tree has a path of 3 hashes", async () => {
    const c = await inclusionCase(LEAVES, 3, 7);
    expect(c.proof.path).toHaveLength(3);
    await expect(verifyInclusion(c.leaf, c.proof, c.root)).resolves.toBe(true);
  });

  it("leaf 6 of the 7-leaf tree has a path of 2 hashes", async () => {
    const c = await inclusionCase(LEAVES, 6, 7);
    expect(c.proof.path).toHaveLength(2);
    await expect(verifyInclusion(c.leaf, c.proof, c.root)).resolves.toBe(true);
  });
});

describe("verifyConsistency: valid proofs (HTS-6.1, HTS-6.7)", () => {
  for (let newSize = 1; newSize <= MAX_SIZE; newSize++) {
    it(`every old size up to a new size of ${newSize} verifies`, async () => {
      for (let oldSize = 1; oldSize <= newSize; oldSize++) {
        const c = await consistencyCase(LEAVES, oldSize, newSize);
        const ok = await verifyConsistency(c.oldRoot, c.newRoot, c.proof);
        expect(ok, `${oldSize} into ${newSize}`).toBe(true);
      }
    });
  }

  it("the proof does not verify against another new root", async () => {
    const c = await consistencyCase(LEAVES, 3, 7);
    const other = await mth(LEAVES.slice(0, 8));
    await expect(verifyConsistency(c.oldRoot, other, c.proof)).resolves.toBe(false);
  });
});

describe("verifyConsistency: RFC 6962 examples", () => {
  it("3 into 7 has a path of 4 hashes", async () => {
    const c = await consistencyCase(LEAVES, 3, 7);
    expect(c.proof.path).toHaveLength(4);
    await expect(verifyConsistency(c.oldRoot, c.newRoot, c.proof)).resolves.toBe(true);
  });

  it("4 into 7 has a path of 1 hash", async () => {
    const c = await consistencyCase(LEAVES, 4, 7);
    expect(c.proof.path).toHaveLength(1);
    await expect(verifyConsistency(c.oldRoot, c.newRoot, c.proof)).resolves.toBe(true);
  });

  it("1 into 3 verifies", async () => {
    const c = await consistencyCase(LEAVES, 1, 3);
    await expect(verifyConsistency(c.oldRoot, c.newRoot, c.proof)).resolves.toBe(true);
  });

  it("2 into 3 has a path of 1 hash", async () => {
    const c = await consistencyCase(LEAVES, 2, 3);
    expect(c.proof.path).toHaveLength(1);
    await expect(verifyConsistency(c.oldRoot, c.newRoot, c.proof)).resolves.toBe(true);
  });
});
