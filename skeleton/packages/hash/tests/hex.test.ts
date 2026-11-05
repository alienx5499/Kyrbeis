import { describe, expect, it } from "vitest";
import { emptyRoot, fromHex, leafHash, nodeHash, toHex } from "../src/index.js";
import { bytesToHex, hexToBytes, utf8, vectors } from "./support/vectors.js";

/** SHA-256 straight from WebCrypto, so the expected side does not use src. */
async function sha256(bytes: Uint8Array): Promise<Uint8Array> {
  // Copy into a fresh ArrayBuffer-backed array so the BufferSource type matches.
  return new Uint8Array(
    await globalThis.crypto.subtle.digest("SHA-256", new Uint8Array(bytes)),
  );
}

function withPrefix(prefix: number, ...parts: Uint8Array[]): Uint8Array {
  const total = 1 + parts.reduce((n, p) => n + p.length, 0);
  const out = new Uint8Array(total);
  out[0] = prefix;
  let at = 1;
  for (const p of parts) {
    out.set(p, at);
    at += p.length;
  }
  return out;
}

const HASH_A = hexToBytes(vectors.node_test.left_hash);
const HASH_B = hexToBytes(vectors.node_test.right_hash);

describe("toHex / fromHex (HTS-2.6)", () => {
  it("toHex writes lowercase, two characters per byte", () => {
    expect(toHex(new Uint8Array([0x00, 0x0f, 0xa5, 0xff]))).toBe("000fa5ff");
  });

  it("toHex of no bytes is the empty string", () => {
    expect(toHex(new Uint8Array(0))).toBe("");
  });

  it("fromHex reads lowercase and uppercase digits", () => {
    expect(Array.from(fromHex("000fa5ff"))).toEqual([0x00, 0x0f, 0xa5, 0xff]);
    expect(Array.from(fromHex("000FA5FF"))).toEqual([0x00, 0x0f, 0xa5, 0xff]);
  });

  it("fromHex of the empty string is no bytes", () => {
    expect(fromHex("").length).toBe(0);
  });

  it("fromHex rejects odd length", () => {
    expect(() => fromHex("abc")).toThrow(Error);
    expect(() => fromHex("a")).toThrow(Error);
  });

  it("fromHex rejects characters outside 0-9a-fA-F", () => {
    for (const bad of ["zz", "0x12", " 12", "12 ", "1g", "12\n", "é1"]) {
      expect(() => fromHex(bad), JSON.stringify(bad)).toThrow(Error);
    }
  });

  it("fromHex round-trips a vector hash", () => {
    expect(toHex(fromHex(vectors.empty_root))).toBe(vectors.empty_root);
  });
});

describe("leafHash (HTS-5.2)", () => {
  it("is SHA-256 of 0x00 followed by the input", async () => {
    const input = utf8("kyrbeis");
    const expected = await sha256(withPrefix(0x00, input));
    expect(bytesToHex(await leafHash(input))).toBe(bytesToHex(expected));
  });

  it("differs from the plain SHA-256 of the input (the prefix is used)", async () => {
    const input = utf8("kyrbeis");
    expect(bytesToHex(await leafHash(input))).not.toBe(bytesToHex(await sha256(input)));
  });

  it("of empty input is SHA-256 of the single byte 0x00", async () => {
    const out = await leafHash(new Uint8Array(0));
    expect(out.length).toBe(32);
    expect(bytesToHex(out)).toBe(
      "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
    );
  });

  for (const t of vectors.leaf_tests) {
    it(`matches expected_hash of leaf vector ${t.name}`, async () => {
      expect(bytesToHex(await leafHash(utf8(t.canonical)))).toBe(t.expected_hash);
    });
  }

  for (const leaf of vectors.merkle.leaves) {
    it(`matches leaf_hash of merkle leaf ${leaf.input}`, async () => {
      expect(bytesToHex(await leafHash(utf8(leaf.input)))).toBe(leaf.leaf_hash);
    });
  }
});

describe("nodeHash (HTS-5.3, HTS-7.2)", () => {
  it("matches node_test.expected_hash, all 64 characters", async () => {
    const out = await nodeHash(HASH_A, HASH_B);
    expect(out.length).toBe(32);
    expect(bytesToHex(out)).toBe(vectors.node_test.expected_hash);
  });

  it("is SHA-256 of 0x01 followed by left then right", async () => {
    const expected = await sha256(withPrefix(0x01, HASH_A, HASH_B));
    expect(bytesToHex(await nodeHash(HASH_A, HASH_B))).toBe(bytesToHex(expected));
  });

  it("depends on the order of its arguments", async () => {
    expect(bytesToHex(await nodeHash(HASH_B, HASH_A))).not.toBe(
      vectors.node_test.expected_hash,
    );
  });
});

describe("nodeHash rejects wrong-length hashes (HTS-2.8)", () => {
  const cases: [string, Uint8Array, Uint8Array][] = [
    ["left 31 bytes", new Uint8Array(31), HASH_B],
    ["right 31 bytes", HASH_A, new Uint8Array(31)],
    ["left 33 bytes", new Uint8Array(33), HASH_B],
    ["right 33 bytes", HASH_A, new Uint8Array(33)],
    ["left empty", new Uint8Array(0), HASH_B],
    ["right empty", HASH_A, new Uint8Array(0)],
  ];
  for (const [name, left, right] of cases) {
    it(`rejects with RangeError: ${name}`, async () => {
      await expect(nodeHash(left, right)).rejects.toBeInstanceOf(RangeError);
    });
  }
});

describe("emptyRoot (HTS-5.4, HTS-7.2)", () => {
  it("matches empty_root, all 64 characters", async () => {
    const out = await emptyRoot();
    expect(out.length).toBe(32);
    expect(bytesToHex(out)).toBe(vectors.empty_root);
  });

  it("is SHA-256 of zero bytes", async () => {
    const expected = await sha256(new Uint8Array(0));
    expect(bytesToHex(await emptyRoot())).toBe(bytesToHex(expected));
  });
});
