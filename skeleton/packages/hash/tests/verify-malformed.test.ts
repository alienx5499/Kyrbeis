// Malformed inclusion proofs: every case starts from the valid proof INC
// (leaf 3 in a tree of 7) and changes one thing, so it fails for one reason.
// The consistency counterpart is verify-malformed-consistency.test.ts.
import { describe, expect, it } from "vitest";
import {
  bytesOfLength,
  fakePath,
  flipBit,
  INC,
  inclusion,
  NOT_HASHES,
  NOT_NUMBERS,
  NOT_OBJECTS,
  NOT_SAFE_NUMBERS,
  pathEntry,
  replaceEntry,
} from "./support/proofs.js";

const { leaf, proof, root } = INC;

/** The valid proof with some fields replaced. */
function proofWith(over: Record<string, unknown>): unknown {
  return { ...proof, ...over };
}

// Arguments are read by position, not through default parameters, because a default
// would replace an explicit `undefined` with the valid value and the case would test nothing.
async function expectFalse(...args: unknown[]): Promise<void> {
  const l = args.length > 0 ? args[0] : leaf;
  const p = args.length > 1 ? args[1] : proof;
  const r = args.length > 2 ? args[2] : root;
  await expect(inclusion(l, p, r)).resolves.toBe(false);
}

describe("verifyInclusion: the unmodified proof is valid (so false below means something)", () => {
  it("returns true for leaf 3 of 7 with its reference path", async () => {
    expect(proof.path).toHaveLength(3);
    await expect(inclusion(leaf, proof, root)).resolves.toBe(true);
  });
});

describe("verifyInclusion: sizes and indices (HTS-6.3, HTS-6.4)", () => {
  it("tree_size 0 returns false", async () => {
    await expectFalse(leaf, { leaf_index: 0, tree_size: 0, path: [] }, root);
  });

  it("tree_size 0 with a non-empty path returns false", async () => {
    await expectFalse(leaf, proofWith({ leaf_index: 0, tree_size: 0 }), root);
  });

  it("leaf_index equal to tree_size returns false", async () => {
    await expectFalse(leaf, proofWith({ leaf_index: 7 }));
  });

  it("leaf_index above tree_size returns false", async () => {
    await expectFalse(leaf, proofWith({ leaf_index: 8 }));
    await expectFalse(leaf, proofWith({ leaf_index: 1000 }));
  });

  it("a negative leaf_index returns false", async () => {
    await expectFalse(leaf, proofWith({ leaf_index: -1 }));
  });

  it("a negative tree_size returns false", async () => {
    await expectFalse(leaf, proofWith({ tree_size: -7 }));
    await expectFalse(leaf, proofWith({ leaf_index: -1, tree_size: -1, path: [] }));
  });

  for (const [name, value] of NOT_SAFE_NUMBERS) {
    it(`tree_size ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ tree_size: value }));
    });
    it(`leaf_index ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ leaf_index: value }));
    });
  }

  for (const [name, value] of NOT_NUMBERS) {
    it(`tree_size as ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ tree_size: value }));
    });
    it(`leaf_index as ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ leaf_index: value }));
    });
  }
});

describe("verifyInclusion: path length (HTS-6.1, HTS-6.6)", () => {
  it("a path one hash too short returns false", async () => {
    await expectFalse(leaf, proofWith({ path: proof.path.slice(0, 2) }));
  });

  it("an empty path for a tree of 7 returns false", async () => {
    await expectFalse(leaf, proofWith({ path: [] }));
  });

  it("a path one hash too long returns false", async () => {
    await expectFalse(leaf, proofWith({ path: [...proof.path, pathEntry(proof.path, 0)] }));
  });

  for (const length of [65, 66, 1000]) {
    it(`a path of ${length} hashes returns false for a tree of 7`, async () => {
      await expectFalse(leaf, proofWith({ path: fakePath(length) }));
    });

    it(`a path of ${length} hashes returns false for the largest safe tree`, async () => {
      const big = proofWith({
        leaf_index: 0,
        tree_size: Number.MAX_SAFE_INTEGER,
        path: fakePath(length),
      });
      await expectFalse(leaf, big);
    });
  }

  it("a 66-hash path made of the real path plus padding returns false", async () => {
    const padded = [...proof.path, ...fakePath(63)];
    expect(padded).toHaveLength(66);
    await expectFalse(leaf, proofWith({ path: padded }));
  });
});

describe("verifyInclusion: hashes (HTS-6.3)", () => {
  for (const length of [0, 31, 33]) {
    it(`a ${length}-byte leaf returns false`, async () => {
      await expectFalse(bytesOfLength(length));
    });

    it(`a ${length}-byte root returns false`, async () => {
      await expectFalse(leaf, proof, bytesOfLength(length));
    });

    for (const at of [0, 2]) {
      it(`a ${length}-byte path entry at ${at} returns false`, async () => {
        const path = replaceEntry(proof.path, at, bytesOfLength(length));
        await expectFalse(leaf, proofWith({ path }));
      });
    }
  }

  it("a flipped bit in the leaf returns false", async () => {
    await expectFalse(flipBit(leaf));
  });

  it("a flipped bit in the root returns false", async () => {
    await expectFalse(leaf, proof, flipBit(root));
  });

  it("a flipped bit in one path hash returns false", async () => {
    const path = replaceEntry(proof.path, 1, flipBit(pathEntry(proof.path, 1)));
    await expectFalse(leaf, proofWith({ path }));
  });

  for (const [name, value] of [
    ["null", null],
    ["undefined", undefined],
  ] as const) {
    it(`a leaf of ${name} returns false`, async () => {
      await expectFalse(value);
    });
    it(`a root of ${name} returns false`, async () => {
      await expectFalse(leaf, proof, value);
    });
  }

  for (const [name, value] of NOT_HASHES) {
    it(`a leaf given as ${name} returns false`, async () => {
      await expectFalse(value);
    });
    it(`a path entry given as ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ path: replaceEntry(proof.path, 1, value) }));
    });
  }
});

describe("verifyInclusion: proof and path shapes (HTS-6.2)", () => {
  for (const [name, value] of NOT_OBJECTS) {
    it(`a proof of ${name} returns false`, async () => {
      await expectFalse(leaf, value);
    });
    it(`a path of ${name} returns false`, async () => {
      await expectFalse(leaf, proofWith({ path: value }));
    });
  }

  it("a proof that is an empty object returns false", async () => {
    await expectFalse(leaf, {});
  });

  it("a path that is a plain object returns false", async () => {
    await expectFalse(leaf, proofWith({ path: { ...proof.path, length: 3 } }));
  });
});
