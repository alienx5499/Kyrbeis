// Tests for the offline bundle verifier. The sample bundle is written by the Rust test
// `bundle_holds_every_revision_and_proof`; these tests only read it.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { ROWS as SHARED_ROWS } from "../../../../skeleton/packages/hash/tests/support/revision-table.js";
import { verifyBundle } from "../src/check.js";
import { revisionReason } from "../src/revision.js";
import { must } from "./must.js";

interface Rev {
  canonical: { data: { totals: Record<string, string>; date: string }; meta: { reason: string } };
}
type Obj = { revisions: Rev[] } & Record<string, unknown>;
const revOf = (b: Obj, i: number): Rev => must(b.revisions[i], `revision ${i}`);

const root = join(import.meta.dirname, "..");
const sampleText = readFileSync(join(root, "fixtures", "bundle.sample.json"), "utf8");
const sample = (): Obj => JSON.parse(sampleText) as Obj;

/** verifyBundle may be sync or async; awaiting works for both. */
async function run(bundle: unknown) {
  return await verifyBundle(bundle);
}

function anyFailed(r: { revisions: { status: string }[] }): boolean {
  return r.revisions.some((x) => x.status === "failed");
}

function sourceFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? sourceFiles(p) : [p];
  });
}

describe("verifyBundle", () => {
  // proves I11.2, I11.3
  it("bundle_verifies_offline", async () => {
    const r = await run(sample());
    expect(r.bundleErrors).toEqual([]);
    expect(r.revisions.map((x) => x.seq)).toEqual([0, 4, 6]);
    expect(r.revisions.every((x) => x.status === "verified")).toBe(true);
    expect(r.ok).toBe(true);
  });

  // proves I11.4
  it("tampered_amount_fails", async () => {
    const b = sample();
    revOf(b, 1).canonical.data.totals.total = "1";
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[1]?.status).toBe("failed");
    expect(r.revisions[0]?.status).toBe("verified");
  });

  // proves I11.4
  it("tampered_reason_fails", async () => {
    const b = sample();
    revOf(b, 2).canonical.meta.reason = "customer request";
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[2]?.status).toBe("failed");
    expect(r.revisions[2]?.reason).toBeTruthy();
  });

  // proves I11.4
  it("reordered_revisions_fail", async () => {
    const b = sample();
    [b.revisions[0], b.revisions[1]] = [revOf(b, 1), revOf(b, 0)];
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(anyFailed(r)).toBe(true);
  });

  // proves H2.1, H2.2
  it("tip_seq_must_match_tree_size", async () => {
    const b = sample();
    b.digest = { ...(b.digest as Record<string, unknown>), tip_seq: 4, tree_size: 9 };
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(r.bundleErrors).toContain("digest tip_seq 4 does not match tree_size 9");
  });

  // proves H2.1, H2.2
  describe("truncated_bundle_is_flagged", () => {
    it("flags a bundle whose list ends before the claimed newest revision", async () => {
      const b = sample();
      b.revisions.pop(); // drop the newest revision; the claim still says version 2, seq 6
      const r = await run(b);
      expect(r.ok).toBe(false);
      // The existing "current differs from the newest revision's data" error also mentions
      // "newest", so the reason must name the claim itself.
      expect(r.bundleErrors.some((e) => /claim/i.test(e))).toBe(true);
    });

    it("fails a bundle with no newest-version claim", async () => {
      const b = sample();
      delete b.newest_version;
      delete b.newest_seq;
      const r = await run(b);
      expect(r.ok).toBe(false);
      expect(r.bundleErrors).toContain("no newest-version claim");
    });

    it("passes a bundle whose list ends at the claim", async () => {
      const b = sample();
      expect(b.newest_version).toBe(2);
      expect(b.newest_seq).toBe(6);
      const r = await run(b);
      expect(r.bundleErrors).toEqual([]);
      expect(r.ok).toBe(true);
    });
  });

  it("rejects input that is not a bundle", async () => {
    const r = await run({ format: "other" });
    expect(r.ok).toBe(false);
    expect(r.bundleErrors.length).toBeGreaterThan(0);
  });
});

describe("verifier sources", () => {
  // proves I6.6
  it("no_float_in_verifier_money", () => {
    const files = sourceFiles(join(root, "src")).filter((f) => /\.(ts|html)$/.test(f));
    expect(files.length).toBeGreaterThan(0);
    for (const f of files) {
      const text = readFileSync(f, "utf8");
      expect(text, f).not.toMatch(/parseFloat/);
      expect(text, f).not.toMatch(/toFixed/);
      expect(text, f).not.toMatch(/\bNumber\(/);
    }
  });
});

type Tamper =
  | { kind: "amount"; rev: number; field: number; digit: number }
  | { kind: "reason"; rev: number; suffix: string }
  | { kind: "date"; rev: number; suffix: string }
  | { kind: "order"; a: number; b: number };

const AMOUNT_FIELDS = ["taxable", "cgst", "sgst", "igst", "total"] as const;

const tamperArb: fc.Arbitrary<Tamper> = fc.oneof(
  fc.record({
    kind: fc.constant("amount" as const),
    rev: fc.nat(2),
    field: fc.nat(AMOUNT_FIELDS.length - 1),
    digit: fc.nat(9),
  }),
  fc.record({
    kind: fc.constant("reason" as const),
    rev: fc.nat(2),
    suffix: fc.string({ minLength: 1, maxLength: 8 }),
  }),
  fc.record({
    kind: fc.constant("date" as const),
    rev: fc.nat(2),
    suffix: fc.string({ minLength: 1, maxLength: 4 }),
  }),
  fc
    .record({ a: fc.nat(2), b: fc.nat(2) })
    .filter(({ a, b }) => a !== b)
    .map(({ a, b }) => ({ kind: "order" as const, a, b })),
);

function apply(b: Obj, t: Tamper): void {
  if (t.kind === "order") {
    [b.revisions[t.a], b.revisions[t.b]] = [revOf(b, t.b), revOf(b, t.a)];
  } else if (t.kind === "amount") {
    const totals = revOf(b, t.rev).canonical.data.totals;
    const name = AMOUNT_FIELDS[t.field] as string;
    // Appending a digit always changes the string.
    totals[name] = `${totals[name]}${t.digit}`;
  } else if (t.kind === "reason") {
    revOf(b, t.rev).canonical.meta.reason += t.suffix;
  } else {
    revOf(b, t.rev).canonical.data.date += t.suffix;
  }
}

describe("Property 8", () => {
  // Feature: invoice-trail, Property 8: Any tampering is detected by the verifier
  // proves I11.2, I11.3, I11.4
  it("Feature: invoice-trail, Property 8", async () => {
    await fc.assert(
      fc.asyncProperty(tamperArb, async (t) => {
        const b = sample();
        apply(b, t);
        const r = await run(b);
        return r.ok === false && anyFailed(r);
      }),
      { numRuns: 256 },
    );
  });
});

// revision_check_shared: every row of the one table, through the verifier's revision check.
// proves T9.2, T9.4
const SHARED_REASON = {
  leaf: /leaf hash does not match|leaf_index differs|does not cover this seq/,
  path: /not valid hex|cannot be checked/,
  root: /does not reach the digest root|tree_size differs/,
};

describe("revision_check_shared (verifier)", () => {
  it.each(SHARED_ROWS)("$name", async ({ value, expected }) => {
    const { revision, inclusion, digest } = value;
    const rev = {
      version: revision.canonical.version,
      seq: revision.seq,
      canonical: revision.canonical,
      leaf_hash: revision.leaf_hash,
      inclusion,
    };
    const reason = await revisionReason(rev, revision.canonical.document_id, digest);
    if (expected === null) expect(reason).toBeNull();
    else expect(reason).toMatch(SHARED_REASON[expected]);
  });
});
