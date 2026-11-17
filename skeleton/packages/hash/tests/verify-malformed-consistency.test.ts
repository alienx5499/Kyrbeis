// Malformed consistency proofs: every case starts from a valid proof built by
// the reference prover and changes one thing, so it fails for one reason.
// CON is 3 into 7 (old size not a power of two, 4 hashes); CON_POW2 is 4 into 7.
import { describe, expect, it } from "vitest";
import {
  bytesOfLength,
  CON,
  CON_POW2,
  consistency,
  fakePath,
  flipBit,
  LEAVES,
  NOT_HASHES,
  NOT_NUMBERS,
  NOT_OBJECTS,
  NOT_SAFE_NUMBERS,
  pathEntry,
  replaceEntry,
} from "./support/proofs.js";
import { consistencyCase } from "./support/reference.js";

const { oldRoot, newRoot, proof } = CON;

function proofWith(over: Record<string, unknown>): unknown {
  return { ...proof, ...over };
}

// Arguments are read by position, not through default parameters, because a default
// would replace an explicit `undefined` with the valid value and the case would test nothing.
async function expectFalse(...args: unknown[]): Promise<void> {
  const o = args.length > 0 ? args[0] : oldRoot;
  const n = args.length > 1 ? args[1] : newRoot;
  const p = args.length > 2 ? args[2] : proof;
  await expect(consistency(o, n, p)).resolves.toBe(false);
}

describe("verifyConsistency: the unmodified proofs are valid (so false below means something)", () => {
  it("returns true for 3 into 7 with its reference path", async () => {
    expect(proof.path).toHaveLength(4);
    await expect(consistency(oldRoot, newRoot, proof)).resolves.toBe(true);
  });

  it("returns true for 4 into 7 with its reference path", async () => {
    expect(CON_POW2.proof.path).toHaveLength(1);
    await expect(consistency(CON_POW2.oldRoot, CON_POW2.newRoot, CON_POW2.proof)).resolves.toBe(
      true,
    );
  });
});

describe("verifyConsistency: equal sizes (HTS-6.7)", () => {
  it("equal sizes, empty path and equal roots return true", async () => {
    const same = await consistencyCase(LEAVES, 5, 5);
    expect(same.proof.path).toHaveLength(0);
    await expect(consistency(same.oldRoot, same.newRoot, same.proof)).resolves.toBe(true);
  });

  it("equal sizes, empty path and unequal roots return false", async () => {
    const same = await consistencyCase(LEAVES, 5, 5);
    await expectFalse(same.oldRoot, flipBit(same.newRoot), same.proof);
    await expectFalse(flipBit(same.oldRoot), same.newRoot, same.proof);
  });

  it("equal sizes, equal roots and a non-empty path return false", async () => {
    const same = await consistencyCase(LEAVES, 5, 5);
    await expectFalse(same.oldRoot, same.newRoot, { ...same.proof, path: fakePath(1) });
  });

  it("old_size 0 equal to new_size 0 returns false", async () => {
    await expectFalse(oldRoot, oldRoot, { old_size: 0, new_size: 0, path: [] });
  });
});

describe("verifyConsistency: sizes (HTS-6.3, HTS-6.5)", () => {
  it("old_size 0 returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ old_size: 0 }));
  });

  it("old_size above new_size returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ old_size: 8 }));
    await expectFalse(oldRoot, newRoot, proofWith({ old_size: 7, new_size: 3 }));
  });

  it("a negative old_size returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ old_size: -3 }));
  });

  it("a negative new_size returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ new_size: -7 }));
    await expectFalse(oldRoot, newRoot, proofWith({ old_size: -7, new_size: -7, path: [] }));
  });

  for (const [name, value] of NOT_SAFE_NUMBERS) {
    it(`old_size ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ old_size: value }));
    });
    it(`new_size ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ new_size: value }));
    });
  }

  for (const [name, value] of NOT_NUMBERS) {
    it(`old_size as ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ old_size: value }));
    });
    it(`new_size as ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ new_size: value }));
    });
  }
});

describe("verifyConsistency: path length (HTS-6.1, HTS-6.6)", () => {
  it("an empty path with old_size below new_size returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ path: [] }));
  });

  it("a path one hash too short returns false", async () => {
    await expectFalse(oldRoot, newRoot, proofWith({ path: proof.path.slice(0, 3) }));
  });

  it("a path one hash too long returns false", async () => {
    await expectFalse(
      oldRoot,
      newRoot,
      proofWith({ path: [...proof.path, pathEntry(proof.path, 0)] }),
    );
  });

  it("a power-of-two old_size with an empty path returns false", async () => {
    await expectFalse(CON_POW2.oldRoot, CON_POW2.newRoot, { ...CON_POW2.proof, path: [] });
  });

  for (const length of [65, 66, 1000]) {
    it(`a path of ${length} hashes returns false for 3 into 7`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ path: fakePath(length) }));
    });

    it(`a path of ${length} hashes returns false for the largest safe sizes`, async () => {
      const big = proofWith({
        old_size: 3,
        new_size: Number.MAX_SAFE_INTEGER,
        path: fakePath(length),
      });
      await expectFalse(oldRoot, newRoot, big);
    });
  }

  it("a 66-hash path made of the real path plus padding returns false", async () => {
    const padded = [...proof.path, ...fakePath(62)];
    expect(padded).toHaveLength(66);
    await expectFalse(oldRoot, newRoot, proofWith({ path: padded }));
  });
});

describe("verifyConsistency: hashes (HTS-6.3)", () => {
  for (const length of [0, 31, 33]) {
    it(`a ${length}-byte old root returns false`, async () => {
      await expectFalse(bytesOfLength(length));
    });

    it(`a ${length}-byte new root returns false`, async () => {
      await expectFalse(oldRoot, bytesOfLength(length));
    });

    for (const at of [0, 3]) {
      it(`a ${length}-byte path entry at ${at} returns false`, async () => {
        const path = replaceEntry(proof.path, at, bytesOfLength(length));
        await expectFalse(oldRoot, newRoot, proofWith({ path }));
      });
    }
  }

  it("a wrong-length root returns false when the sizes are equal", async () => {
    const same = await consistencyCase(LEAVES, 5, 5);
    await expectFalse(bytesOfLength(31), same.newRoot, same.proof);
    await expectFalse(same.oldRoot, bytesOfLength(33), same.proof);
  });

  it("a flipped bit in the old root returns false", async () => {
    await expectFalse(flipBit(oldRoot));
  });

  it("a flipped bit in the new root returns false", async () => {
    await expectFalse(oldRoot, flipBit(newRoot));
  });

  it("the two roots swapped return false", async () => {
    await expectFalse(newRoot, oldRoot);
  });

  it("a flipped bit in one path hash returns false", async () => {
    const path = replaceEntry(proof.path, 2, flipBit(pathEntry(proof.path, 2)));
    await expectFalse(oldRoot, newRoot, proofWith({ path }));
  });

  for (const [name, value] of [
    ["null", null],
    ["undefined", undefined],
  ] as const) {
    it(`an old root of ${name} returns false`, async () => {
      await expectFalse(value);
    });
    it(`a new root of ${name} returns false`, async () => {
      await expectFalse(oldRoot, value);
    });
  }

  for (const [name, value] of NOT_HASHES) {
    it(`an old root given as ${name} returns false`, async () => {
      await expectFalse(value);
    });
    it(`a path entry given as ${name} returns false`, async () => {
      const path = replaceEntry(proof.path, 1, value);
      await expectFalse(oldRoot, newRoot, proofWith({ path }));
    });
  }
});

describe("verifyConsistency: proof and path shapes (HTS-6.2)", () => {
  for (const [name, value] of NOT_OBJECTS) {
    it(`a proof of ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, value);
    });
    it(`a path of ${name} returns false`, async () => {
      await expectFalse(oldRoot, newRoot, proofWith({ path: value }));
    });
  }

  it("a proof that is an empty object returns false", async () => {
    await expectFalse(oldRoot, newRoot, {});
  });
});
