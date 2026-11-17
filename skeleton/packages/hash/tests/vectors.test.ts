import { describe, expect, it } from "vitest";
import {
  canonicalPreimage,
  HashError,
  leafHash,
  type PreimageInput,
  verifyConsistency,
  verifyInclusion,
} from "../src/index.js";
import { caught } from "./support/inputs.js";
import { bytesToHex, hexToBytes, utf8, type VectorPreimage, vectors } from "./support/vectors.js";

// The vector preimages use readonly types; at run time they are plain JSON.
function asInput(preimage: VectorPreimage): PreimageInput {
  return preimage as unknown as PreimageInput;
}

describe("shared vectors: leaf_tests (HTS-7.1)", () => {
  it("the file lists leaf vectors", () => {
    expect(vectors.leaf_tests.length).toBeGreaterThan(0);
  });

  for (const vector of vectors.leaf_tests) {
    it(`${vector.name}: canonical bytes equal the UTF-8 of "canonical"`, () => {
      const bytes = canonicalPreimage(asInput(vector.preimage));
      expect(bytes).toBeInstanceOf(Uint8Array);
      expect(bytes).toEqual(utf8(vector.canonical));
    });

    it(`${vector.name}: leaf hash equals all 64 characters of expected_hash`, async () => {
      expect(vector.expected_hash).toMatch(/^[0-9a-f]{64}$/);
      const bytes = canonicalPreimage(asInput(vector.preimage));
      const hash = await leafHash(bytes);
      expect(hash).toHaveLength(32);
      expect(bytesToHex(hash)).toBe(vector.expected_hash);
    });
  }
});

// serde cannot parse a lone surrogate, so the file holds a marker that this test swaps for one.
function withLoneSurrogate(preimage: VectorPreimage): PreimageInput {
  const text = JSON.stringify(preimage).replaceAll("{{U+D800}}", "\\ud800");
  return JSON.parse(text) as PreimageInput;
}

describe("shared vectors: reject_tests (HTS-7.3)", () => {
  it("the file lists reject vectors", () => {
    expect(vectors.reject_tests.length).toBeGreaterThan(0);
  });

  for (const vector of vectors.reject_tests) {
    it(`${vector.name}: throws HashError ${vector.expected_error}`, () => {
      const error = caught(() => canonicalPreimage(withLoneSurrogate(vector.preimage)));
      expect(error).toBeInstanceOf(HashError);
      expect((error as HashError).code).toBe(vector.expected_error);
    });
  }
});

/** The path hashes of a vector, decoded with the tests' own hex helper. */
function decodePath(path: readonly string[]): Uint8Array[] {
  return path.map(hexToBytes);
}

/** A copy of `path` with bit 0 of byte 0 of entry `i` flipped. */
function flipPathBit(path: readonly Uint8Array[], i: number): Uint8Array[] {
  return path.map((entry, j) => {
    const copy = new Uint8Array(entry);
    if (j === i) {
      copy[0] = (copy[0] ?? 0) ^ 1;
    }
    return copy;
  });
}

/** leaf_hash of merkle.leaves[index], as the vector file defines the leaf of a proof. */
function vectorLeaf(index: number): Uint8Array {
  const leaf = vectors.merkle.leaves[index];
  if (leaf === undefined) {
    throw new Error(`vectors.json has no merkle leaf ${index}`);
  }
  return hexToBytes(leaf.leaf_hash);
}

describe("shared vectors: inclusion_proofs (HTS-7.5)", () => {
  it("the file lists inclusion proofs", () => {
    expect(vectors.merkle.inclusion_proofs.length).toBeGreaterThan(0);
  });

  for (const v of vectors.merkle.inclusion_proofs) {
    const name = `leaf ${v.leaf_index} of ${v.tree_size}`;
    const proof = {
      leaf_index: v.leaf_index,
      tree_size: v.tree_size,
      path: decodePath(v.path),
    };

    it(`${name}: verifies with the stated root`, async () => {
      const ok = await verifyInclusion(vectorLeaf(v.leaf_index), proof, hexToBytes(v.root));
      expect(ok).toBe(true);
    });

    it(`${name}: the stated root is the root listed for that tree size`, () => {
      const listed = vectors.merkle.roots.find((r) => r.tree_size === v.tree_size);
      expect(listed?.root).toBe(v.root);
    });

    for (let i = 0; i < proof.path.length; i++) {
      it(`${name}: fails after bit 0 of byte 0 of path hash ${i} is flipped`, async () => {
        const flipped = { ...proof, path: flipPathBit(proof.path, i) };
        const ok = await verifyInclusion(vectorLeaf(v.leaf_index), flipped, hexToBytes(v.root));
        expect(ok).toBe(false);
      });
    }
  }
});

describe("shared vectors: consistency_proofs (HTS-7.5)", () => {
  it("the file lists consistency proofs", () => {
    expect(vectors.merkle.consistency_proofs.length).toBeGreaterThan(0);
  });

  for (const v of vectors.merkle.consistency_proofs) {
    const name = `${v.old_size} into ${v.new_size}`;
    const proof = {
      old_size: v.old_size,
      new_size: v.new_size,
      path: decodePath(v.path),
    };

    it(`${name}: verifies with the stated roots`, async () => {
      const ok = await verifyConsistency(hexToBytes(v.old_root), hexToBytes(v.new_root), proof);
      expect(ok).toBe(true);
    });

    it(`${name}: the stated roots are the roots listed for those tree sizes`, () => {
      const rootOf = (size: number) => vectors.merkle.roots.find((r) => r.tree_size === size)?.root;
      expect(rootOf(v.old_size)).toBe(v.old_root);
      expect(rootOf(v.new_size)).toBe(v.new_root);
    });

    for (let i = 0; i < proof.path.length; i++) {
      it(`${name}: fails after bit 0 of byte 0 of path hash ${i} is flipped`, async () => {
        const flipped = { ...proof, path: flipPathBit(proof.path, i) };
        const ok = await verifyConsistency(hexToBytes(v.old_root), hexToBytes(v.new_root), flipped);
        expect(ok).toBe(false);
      });
    }
  }
});
