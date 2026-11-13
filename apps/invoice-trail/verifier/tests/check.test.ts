// Tests for the offline bundle verifier. The sample bundle is written by the Rust test
// `bundle_holds_every_revision_and_proof`; these tests only read it.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { verifyBundle } from "../src/check.js";

type Obj = Record<string, any>;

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
    b.revisions[1].canonical.data.totals.total = "1";
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[1]?.status).toBe("failed");
    expect(r.revisions[0]?.status).toBe("verified");
  });

  // proves I11.4
  it("tampered_reason_fails", async () => {
    const b = sample();
    b.revisions[2].canonical.meta.reason = "customer request";
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(r.revisions[2]?.status).toBe("failed");
    expect(r.revisions[2]?.reason).toBeTruthy();
  });

  // proves I11.4
  it("reordered_revisions_fail", async () => {
    const b = sample();
    [b.revisions[0], b.revisions[1]] = [b.revisions[1], b.revisions[0]];
    const r = await run(b);
    expect(r.ok).toBe(false);
    expect(anyFailed(r)).toBe(true);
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
    [b.revisions[t.a], b.revisions[t.b]] = [b.revisions[t.b], b.revisions[t.a]];
  } else if (t.kind === "amount") {
    const totals = b.revisions[t.rev].canonical.data.totals;
    const name = AMOUNT_FIELDS[t.field] as string;
    // Appending a digit always changes the string.
    totals[name] = `${totals[name]}${t.digit}`;
  } else if (t.kind === "reason") {
    b.revisions[t.rev].canonical.meta.reason += t.suffix;
  } else {
    b.revisions[t.rev].canonical.data.date += t.suffix;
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
