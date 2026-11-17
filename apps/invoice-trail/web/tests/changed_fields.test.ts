// Hardening H11.5: changedFields treats a missing key as null, ignores nested key order
// and handles a key named `toString`.
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { changedFields } from "../src/lib/diff.js";

/** The same value with every object's keys in reverse insertion order. */
function reverseKeys(x: unknown): unknown {
  if (Array.isArray(x)) return x.map(reverseKeys);
  if (typeof x === "object" && x !== null) {
    const out: Record<string, unknown> = {};
    for (const k of Object.keys(x).reverse()) {
      Object.defineProperty(out, k, {
        value: reverseKeys((x as Record<string, unknown>)[k]),
        enumerable: true,
        writable: true,
        configurable: true,
      });
    }
    return out;
  }
  return x;
}

const key = fc.constantFrom("a", "b", "c", "toString", "constructor", "total");
const json: fc.Arbitrary<unknown> = fc.letrec((tie) => ({
  leaf: fc.oneof(fc.string(), fc.integer(), fc.boolean(), fc.constant(null)),
  node: fc.oneof(
    { depthSize: "small", withCrossShrink: true },
    tie("leaf"),
    fc.array(tie("node"), { maxLength: 3 }),
    fc.dictionary(key, tie("node"), { maxKeys: 4 }),
  ),
})).node;
const data = fc.dictionary(key, json, { maxKeys: 5 }) as fc.Arbitrary<Record<string, unknown>>;

describe("changedFields", () => {
  it("changedFields_missing_equals_null", () => {
    expect(changedFields({ note: null }, {})).toEqual([]);
    expect(changedFields({}, { note: null })).toEqual([]);
    expect(changedFields({}, { note: "x" })).toEqual(["note"]);
  });

  it("changedFields_ignores_nested_key_order", () => {
    const a = { totals: { total: "100", tax: "18" }, lines: [{ q: 1, r: 2 }] };
    const b = { lines: [{ r: 2, q: 1 }], totals: { tax: "18", total: "100" } };
    expect(changedFields(a, b)).toEqual([]);
  });

  it("changedFields_handles_toString_key", () => {
    expect(changedFields({ toString: null }, {})).toEqual([]);
    expect(changedFields({}, { toString: "x" })).toEqual(["toString"]);
    expect(changedFields({ toString: "x" }, { toString: "x" })).toEqual([]);
  });

  // proves H11.5
  it("Property 5: ignores nested key order and treats a missing key as null", () => {
    fc.assert(
      fc.property(data, (a) => {
        expect(changedFields(a, reverseKeys(a) as Record<string, unknown>)).toEqual([]);
        const withNull: Record<string, unknown> = { ...a };
        Object.defineProperty(withNull, "absent", { value: null, enumerable: true });
        expect(changedFields(a, withNull)).toEqual([]);
      }),
      { numRuns: 300 },
    );
  });
});
