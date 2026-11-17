import { describe, expect, it } from "vitest";
import { emptyRoot, leafHash, merkleRoot, nodeHash } from "../src/index.js";
import { bytesToHex, hexToBytes, utf8, vectors } from "./support/vectors.js";

/** Item `i` of a list, or a thrown error: keeps noUncheckedIndexedAccess honest. */
function at<T>(list: readonly T[], i: number): T {
  const item = list[i];
  if (item === undefined) {
    throw new Error(`test helper: no item at index ${i}`);
  }
  return item;
}

/** The first `n` Merkle leaf hashes from vectors.json, decoded. */
function vectorLeafHashes(n: number): Uint8Array[] {
  return vectors.merkle.leaves.slice(0, n).map((l) => hexToBytes(l.leaf_hash));
}

/** The expected root for tree size `n`, looked up by its `tree_size` field. */
function vectorRoot(n: number): string {
  const entry = vectors.merkle.roots.find((r) => r.tree_size === n);
  if (entry === undefined) {
    throw new Error(`vectors.json has no root for tree_size ${n}`);
  }
  return entry.root;
}

/** Three distinct, valid 32-byte hashes, so a swap or a dropped entry changes the root. */
const LEAVES = vectorLeafHashes(3);

describe("merkleRoot of an empty list (HTS-5.5)", () => {
  it("returns emptyRoot()", async () => {
    const root = await merkleRoot([]);
    expect(root.length).toBe(32);
    expect(bytesToHex(root)).toBe(bytesToHex(await emptyRoot()));
  });

  it("matches the empty_root vector, all 64 characters", async () => {
    expect(bytesToHex(await merkleRoot([]))).toBe(vectors.empty_root);
  });
});

describe("merkleRoot of one leaf (HTS-5.5)", () => {
  it("returns that hash unchanged", async () => {
    const only = at(LEAVES, 0);
    const root = await merkleRoot([only]);
    expect(root.length).toBe(32);
    expect(bytesToHex(root)).toBe(bytesToHex(only));
  });

  it("does not hash the leaf again", async () => {
    const only = at(LEAVES, 0);
    expect(bytesToHex(await merkleRoot([only]))).not.toBe(bytesToHex(await leafHash(only)));
  });

  it("leaves the input list and its bytes as they were", async () => {
    const only = hexToBytes(at(vectors.merkle.leaves, 0).leaf_hash);
    const list = [only];
    await merkleRoot(list);
    expect(list.length).toBe(1);
    expect(bytesToHex(at(list, 0))).toBe(at(vectors.merkle.leaves, 0).leaf_hash);
  });
});

describe("merkleRoot rejects hashes that are not 32 bytes (HTS-2.8)", () => {
  const lengths = [0, 31, 33];

  for (const length of lengths) {
    it(`rejects a lone ${length}-byte entry with RangeError`, async () => {
      await expect(merkleRoot([new Uint8Array(length)])).rejects.toBeInstanceOf(RangeError);
    });

    for (const position of [0, 1, 2]) {
      it(`rejects a ${length}-byte entry at position ${position} of 3 with RangeError`, async () => {
        const list = LEAVES.map((h, i) => (i === position ? new Uint8Array(length) : h));
        await expect(merkleRoot(list)).rejects.toBeInstanceOf(RangeError);
      });
    }
  }

  it("rejects a 31-byte entry at the end of a longer list (n = 7)", async () => {
    const list = [...vectorLeafHashes(6), new Uint8Array(31)];
    await expect(merkleRoot(list)).rejects.toBeInstanceOf(RangeError);
  });

  it("accepts the same list once the bad entry is a real 32-byte hash", async () => {
    const root = await merkleRoot(vectorLeafHashes(7));
    expect(root.length).toBe(32);
  });
});

describe("merkleRoot split rule, worked by hand with nodeHash (HTS-5.6)", () => {
  it("n = 2: node(l0, l1)", async () => {
    const [l0, l1] = [at(LEAVES, 0), at(LEAVES, 1)];
    const expected = await nodeHash(l0, l1);
    expect(bytesToHex(await merkleRoot([l0, l1]))).toBe(bytesToHex(expected));
  });

  it("n = 2: swapping the two leaves changes the root", async () => {
    const [l0, l1] = [at(LEAVES, 0), at(LEAVES, 1)];
    expect(bytesToHex(await merkleRoot([l1, l0]))).not.toBe(bytesToHex(await merkleRoot([l0, l1])));
  });

  it("n = 3: k = 2, so node(node(l0, l1), l2)", async () => {
    const [l0, l1, l2] = [at(LEAVES, 0), at(LEAVES, 1), at(LEAVES, 2)];
    const expected = await nodeHash(await nodeHash(l0, l1), l2);
    expect(bytesToHex(await merkleRoot([l0, l1, l2]))).toBe(bytesToHex(expected));
  });

  it("n = 3: is not the right-leaning node(l0, node(l1, l2))", async () => {
    const [l0, l1, l2] = [at(LEAVES, 0), at(LEAVES, 1), at(LEAVES, 2)];
    const wrong = await nodeHash(l0, await nodeHash(l1, l2));
    expect(bytesToHex(await merkleRoot([l0, l1, l2]))).not.toBe(bytesToHex(wrong));
  });

  it("n = 4: k = 2 (strictly less than 4), so node(node(l0, l1), node(l2, l3))", async () => {
    const [l0, l1, l2, l3] = vectorLeafHashes(4) as [
      Uint8Array,
      Uint8Array,
      Uint8Array,
      Uint8Array,
    ];
    const expected = await nodeHash(await nodeHash(l0, l1), await nodeHash(l2, l3));
    expect(bytesToHex(await merkleRoot([l0, l1, l2, l3]))).toBe(bytesToHex(expected));
  });

  it("n = 5: k = 4, so node(root of the first four, l4)", async () => {
    const [l0, l1, l2, l3, l4] = vectorLeafHashes(5) as [
      Uint8Array,
      Uint8Array,
      Uint8Array,
      Uint8Array,
      Uint8Array,
    ];
    const first4 = await nodeHash(await nodeHash(l0, l1), await nodeHash(l2, l3));
    const expected = await nodeHash(first4, l4);
    expect(bytesToHex(await merkleRoot([l0, l1, l2, l3, l4]))).toBe(bytesToHex(expected));
  });
});

describe("merkleRoot against vectors.json (HTS-7.4)", () => {
  it("vectors.json holds roots for tree sizes 1 to 7", () => {
    for (let n = 1; n <= 7; n++) {
      expect(vectorRoot(n).length, `tree_size ${n}`).toBe(64);
    }
  });

  for (let i = 0; i < 7; i++) {
    it(`leaf ${i}: leaf_hash equals leafHash of the UTF-8 input, all 64 characters`, async () => {
      const leaf = at(vectors.merkle.leaves, i);
      const computed = await leafHash(utf8(leaf.input));
      expect(bytesToHex(computed)).toBe(leaf.leaf_hash);
    });
  }

  for (let n = 1; n <= 7; n++) {
    it(`n = ${n}: root of the first ${n} stated leaf hashes equals the stated root`, async () => {
      const root = await merkleRoot(vectorLeafHashes(n));
      expect(root.length).toBe(32);
      expect(bytesToHex(root)).toBe(vectorRoot(n));
    });

    it(`n = ${n}: root of leaf hashes computed from the inputs equals the stated root`, async () => {
      const leaves = await Promise.all(
        vectors.merkle.leaves.slice(0, n).map((l) => leafHash(utf8(l.input))),
      );
      expect(bytesToHex(await merkleRoot(leaves))).toBe(vectorRoot(n));
    });
  }
});
