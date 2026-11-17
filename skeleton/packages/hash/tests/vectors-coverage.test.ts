// proves H10.5, H10.6: every list in vectors.json is walked, the prefixes match the
// spec, and a `__proto__` key is hashed as an own key.
import { describe, expect, it } from "vitest";
import rawFile from "../../../vectors/vectors.json" with { type: "json" };
import {
  canonicalPreimage,
  leafHash,
  nodeHash,
  type PreimageInput,
  verifyConsistency,
  verifyInclusion,
} from "../src/index.js";
import { withData } from "./support/inputs.js";
import { bytesToHex, hexToBytes, utf8, type VectorPreimage, vectors } from "./support/vectors.js";

const raw = rawFile as unknown as Record<string, unknown>;

/** Lengths of every list in the raw file: the top-level ones and those under `merkle`. */
function rawListLengths(): Record<string, number> {
  const out: Record<string, number> = {};
  const merkle = raw.merkle as Record<string, unknown>;
  for (const [scope, object] of [
    ["", raw],
    ["merkle.", merkle],
  ] as const) {
    for (const [key, value] of Object.entries(object)) {
      if (Array.isArray(value)) {
        out[`${scope}${key}`] = value.length;
      }
    }
  }
  return out;
}

function loneSurrogate(preimage: VectorPreimage): PreimageInput {
  const text = JSON.stringify(preimage).replaceAll("{{U+D800}}", "\\ud800");
  return JSON.parse(text) as PreimageInput;
}

async function sha256Hex(...parts: Uint8Array[]): Promise<string> {
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const part of parts) {
    all.set(part, at);
    at += part.length;
  }
  return bytesToHex(new Uint8Array(await crypto.subtle.digest("SHA-256", all)));
}

type Walker = (skipFirst: boolean) => Promise<number>;

/** Each walker exercises the entries it is given and returns how many it exercised. */
const walkers: Record<string, Walker> = {
  leaf_tests: async (skip) => {
    let n = 0;
    for (const v of skip ? vectors.leaf_tests.slice(1) : vectors.leaf_tests) {
      const bytes = canonicalPreimage(v.preimage as unknown as PreimageInput);
      expect(bytesToHex(bytes)).toBe(bytesToHex(utf8(v.canonical)));
      expect(bytesToHex(await leafHash(bytes))).toBe(v.expected_hash);
      n++;
    }
    return n;
  },
  reject_tests: async (skip) => {
    let n = 0;
    for (const v of skip ? vectors.reject_tests.slice(1) : vectors.reject_tests) {
      expect(() => canonicalPreimage(loneSurrogate(v.preimage))).toThrow();
      n++;
    }
    return n;
  },
  "merkle.leaves": async (skip) => {
    let n = 0;
    for (const v of skip ? vectors.merkle.leaves.slice(1) : vectors.merkle.leaves) {
      expect(bytesToHex(await leafHash(utf8(v.input)))).toBe(v.leaf_hash);
      n++;
    }
    return n;
  },
  "merkle.roots": async (skip) => {
    let n = 0;
    for (const v of skip ? vectors.merkle.roots.slice(1) : vectors.merkle.roots) {
      expect(v.root).toMatch(/^[0-9a-f]{64}$/);
      n++;
    }
    return n;
  },
  "merkle.inclusion_proofs": async (skip) => {
    let n = 0;
    const list = vectors.merkle.inclusion_proofs;
    for (const v of skip ? list.slice(1) : list) {
      const leaf = vectors.merkle.leaves[v.leaf_index];
      const proof = {
        leaf_index: v.leaf_index,
        tree_size: v.tree_size,
        path: v.path.map(hexToBytes),
      };
      expect(
        await verifyInclusion(hexToBytes(leaf?.leaf_hash ?? ""), proof, hexToBytes(v.root)),
      ).toBe(true);
      n++;
    }
    return n;
  },
  "merkle.consistency_proofs": async (skip) => {
    let n = 0;
    const list = vectors.merkle.consistency_proofs;
    for (const v of skip ? list.slice(1) : list) {
      const proof = { old_size: v.old_size, new_size: v.new_size, path: v.path.map(hexToBytes) };
      expect(await verifyConsistency(hexToBytes(v.old_root), hexToBytes(v.new_root), proof)).toBe(
        true,
      );
      n++;
    }
    return n;
  },
};

describe("shared vectors: every list is walked (H10.5)", () => {
  it("the walkers cover exactly the lists found in the raw file", () => {
    expect(Object.keys(walkers).sort()).toEqual(Object.keys(rawListLengths()).sort());
  });

  for (const [list, expected] of Object.entries(rawListLengths())) {
    it(`${list}: entries checked equal the ${expected} keys in the file`, async () => {
      expect(await (walkers[list] as Walker)(false)).toBe(expected);
    });

    it(`${list}: a walk that skips an entry is detected by the count`, async () => {
      expect(await (walkers[list] as Walker)(true)).not.toBe(expected);
    });
  }
});

describe("leaf and node prefixes (HSH-3.1, HSH-4.1)", () => {
  const LEAF_PREFIX = Uint8Array.of(0x00);
  const NODE_PREFIX = Uint8Array.of(0x01);

  it("leaf_vector_prefixes_match_the_spec", async () => {
    const tests = raw.leaf_tests as { canonical: string; expected_hash: string }[];
    expect(tests.length).toBeGreaterThan(0);
    for (const t of tests) {
      const bytes = utf8(t.canonical);
      expect(await sha256Hex(LEAF_PREFIX, bytes)).toBe(t.expected_hash);
      expect(bytesToHex(await leafHash(bytes))).toBe(t.expected_hash);
    }
    const node = raw.node_test as { left_hash: string; right_hash: string; expected_hash: string };
    const left = hexToBytes(node.left_hash);
    const right = hexToBytes(node.right_hash);
    expect(await sha256Hex(NODE_PREFIX, left, right)).toBe(node.expected_hash);
    expect(bytesToHex(await nodeHash(left, right))).toBe(node.expected_hash);
  });
});

describe("canonical object keys (H10.6)", () => {
  it("canonical_object_with___proto___key_hashes_as_own_key", async () => {
    // JSON.parse makes `__proto__` an own property; an object literal would not.
    const data = JSON.parse('{"__proto__":{"a":1},"b":2}');
    expect(Object.hasOwn(data, "__proto__")).toBe(true);
    const bytes = canonicalPreimage(withData(data));
    const text = new TextDecoder().decode(bytes);
    expect(text).toContain('"data":{"__proto__":{"a":1},"b":2}');
    const plain = canonicalPreimage(withData({ b: 2 }));
    expect(bytesToHex(await leafHash(bytes))).not.toBe(bytesToHex(await leafHash(plain)));
  });
});
