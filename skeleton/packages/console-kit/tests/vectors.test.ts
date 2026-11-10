import { toHex, leafHash } from "@kyrbeis/hash";
import { describe, expect, it } from "vitest";
import { flipHexByte } from "./support/flip.js";
import { fakeFetch } from "./support/fakeFetch.js";
import { inclusionCase, inclusionProofs, leaves, utf8 } from "./support/vectors.js";

describe("vectors support (C13.1)", () => {
  it("lists leaves and inclusion proofs", () => {
    expect(leaves.length).toBeGreaterThan(0);
    expect(inclusionProofs.length).toBeGreaterThan(0);
  });

  it("leaf_hash equals leafHash of the UTF-8 input for every leaf", async () => {
    for (const leaf of leaves) {
      expect(toHex(await leafHash(utf8(leaf.input)))).toBe(leaf.leaf_hash);
    }
  });

  it("every inclusion vector resolves a leaf and a digest root", () => {
    for (const v of inclusionProofs) {
      const c = inclusionCase(v);
      expect(c.proof.leaf_hash).toBe(leaves[v.leaf_index]?.leaf_hash);
      expect(c.digest.root).toBe(v.root);
    }
  });
});

describe("flip and fakeFetch helpers (C13.7)", () => {
  it("flipHexByte changes exactly one byte and keeps length", () => {
    const hex = "00".repeat(32);
    const out = flipHexByte(hex, 5, 0x81);
    expect(out).not.toBe(hex);
    expect(out).toHaveLength(64);
    expect(out.slice(10, 12)).toBe("81");
  });

  it("fakeFetch records calls and replies from the route map", async () => {
    const { fetch, calls } = fakeFetch({ "http://x/a": { body: { ok: 1 } } });
    const res = await fetch("http://x/a", { method: "GET" });
    expect(await res.json()).toEqual({ ok: 1 });
    expect((await fetch("http://x/missing")).status).toBe(404);
    expect(calls.map((c) => c.url)).toEqual(["http://x/a", "http://x/missing"]);
  });
});
