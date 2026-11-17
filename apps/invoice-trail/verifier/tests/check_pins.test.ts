// One test per Verifier check (H4.1): each changes exactly one thing in the sample bundle
// and asserts the exact reason text. Removing a check in check.ts or revision.ts must break
// the test named for it.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { PreimageInput } from "@kyrbeis/hash";
import { canonicalPreimage, leafHash, toHex } from "@kyrbeis/hash";
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { verifyBundle } from "../src/check.js";
import { must } from "./must.js";

type Obj = Record<string, unknown>;
interface Rev {
  seq: number;
  version: number;
  leaf_hash: string;
  canonical: { data: { totals: Record<string, string> } };
  inclusion: { leaf_index: number; tree_size: number; path: string[] };
}
interface Bundle extends Obj {
  revisions: Rev[];
  digest: { root: string; tip_seq: number; tree_size: number };
  current: Obj;
}

const sampleText = readFileSync(
  join(import.meta.dirname, "..", "fixtures", "bundle.sample.json"),
  "utf8",
);
const sample = (): Bundle => JSON.parse(sampleText) as Bundle;
const rev = (b: Bundle, i: number): Rev => must(b.revisions[i], `revision ${i}`);

describe("every check is pinned by a failing case", () => {
  // proves H4.1
  it("wrong_document_id_fails_with_reason", async () => {
    const b = sample();
    b.document_id = "00000000-0000-4000-8000-0000000000ff";
    const r = await verifyBundle(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[0]?.reason).toBe("document_id differs from the bundle");
  });

  // proves H4.1
  it("forged_leaf_hash_matching_tampered_content_fails_on_inclusion", async () => {
    const b = sample();
    const target = rev(b, 1);
    target.canonical.data.totals.total = "1";
    target.leaf_hash = toHex(
      await leafHash(canonicalPreimage(target.canonical as unknown as PreimageInput)),
    );
    const r = await verifyBundle(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[1]?.reason).toBe("inclusion proof does not reach the digest root");
  });

  // proves H4.1
  it("stale_leaf_hash_with_valid_proof_fails", async () => {
    const b = sample();
    rev(b, 1).canonical.data.totals.total = "1";
    const r = await verifyBundle(b);
    expect(r.revisions[1]?.reason).toBe("leaf hash does not match the revision content");
  });

  // proves H4.1
  it("leaf_index_not_seq_fails", async () => {
    const b = sample();
    rev(b, 1).inclusion.leaf_index = 5;
    const r = await verifyBundle(b);
    expect(r.revisions[1]?.reason).toBe("leaf_index differs from seq");
  });

  // proves H4.1
  it("proof_tree_size_not_digest_fails", async () => {
    const b = sample();
    rev(b, 1).inclusion.tree_size = b.digest.tree_size + 1;
    const r = await verifyBundle(b);
    expect(r.revisions[1]?.reason).toBe("proof tree_size differs from the digest");
  });

  // proves H4.1
  it("seq_beyond_tip_fails", async () => {
    const b = sample();
    b.digest.tip_seq = 5;
    b.digest.tree_size = 6;
    const r = await verifyBundle(b);
    expect(r.revisions[2]?.reason).toBe("digest does not cover this seq");
  });

  // proves H4.1
  it("equal_seq_twice_fails", async () => {
    const b = sample();
    rev(b, 1).seq = rev(b, 0).seq;
    const r = await verifyBundle(b);
    expect(r.revisions[1]?.reason).toBe("seq does not increase");
  });

  // proves H4.1
  it("version_gap_fails", async () => {
    const b = sample();
    rev(b, 2).version = 3;
    const r = await verifyBundle(b);
    expect(r.revisions[2]?.reason).toBe("version 3 found where 2 was expected");
  });

  // proves H4.1
  it("current_differs_from_newest_fails", async () => {
    const b = sample();
    b.current = { ...b.current, date: "1999-01-01" };
    const r = await verifyBundle(b);
    expect(r.bundleErrors).toContain("current differs from the newest revision's data");
  });

  // proves H4.1
  it("wrong_digest_root_fails", async () => {
    const b = sample();
    const first = b.digest.root.startsWith("0") ? "1" : "0";
    b.digest.root = first + b.digest.root.slice(1);
    const r = await verifyBundle(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[0]?.reason).toBe("inclusion proof does not reach the digest root");
  });

  // proves H4.3
  it("bundle_error_alone_makes_ok_false", async () => {
    const b = sample();
    b.current = { ...b.current, date: "1999-01-01" };
    const r = await verifyBundle(b);
    expect(r.revisions.every((x) => x.status === "verified")).toBe(true);
    expect(r.bundleErrors.length).toBe(1);
    expect(r.ok).toBe(false);
  });
});

const keyArb = fc.constantFrom("__proto__", "constructor", "seq", "canonical", "path", "root", "a");
/** An object with real own keys, `__proto__` included, built through JSON.parse. */
const objArb: fc.Arbitrary<unknown> = fc
  .array(fc.tuple(keyArb, fc.jsonValue()), { maxLength: 4 })
  .map((es) =>
    JSON.parse(`{${es.map(([k, v]) => `${JSON.stringify(k)}:${JSON.stringify(v)}`).join(",")}}`),
  );
const junkArb: fc.Arbitrary<unknown> = fc.oneof(
  fc.constant(null),
  fc.integer(),
  fc.double({ noNaN: true }),
  fc.string(),
  fc.boolean(),
  fc.jsonValue(),
  objArb,
  fc.array(fc.oneof(objArb, fc.jsonValue()), { maxLength: 4 }),
);

describe("Property 2", () => {
  // Feature: hardening, Property 2: The Verifier never throws
  // proves H4.2
  it("malformed_bundle_json_shapes_never_throw", async () => {
    await fc.assert(
      fc.asyncProperty(
        fc.constantFrom("revisions", "path", "digest", "revision0", "root"),
        junkArb,
        async (where, junk) => {
          const b = sample();
          if (where === "revisions") b.revisions = junk as Rev[];
          else if (where === "digest") b.digest = junk as Bundle["digest"];
          else if (where === "path") rev(b, 1).inclusion.path = junk as string[];
          else if (where === "revision0") b.revisions[0] = junk as Rev;
          else b.digest = { ...b.digest, root: junk as string };
          const r = await verifyBundle(b);
          return r.ok === false;
        },
      ),
      { numRuns: 256 },
    );
    // Whole-input shapes: the top level itself may be anything.
    await fc.assert(
      fc.asyncProperty(junkArb, async (junk) => (await verifyBundle(junk)).ok === false),
      { numRuns: 256 },
    );
  });
});
