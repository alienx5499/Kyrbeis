// Self-checks of the generators in tests/support/gen.ts (design: "Generator").
// They make sure Properties 2 and 3 cannot pass vacuously. The properties
// themselves live in properties-canonical.test.ts.

import { describe, expect, it } from "vitest";
import type { Json, PreimageInput } from "../src/index.js";
import { canonicalPreimage } from "../src/index.js";
import { genPreimage, shuffleKeys, toNfd } from "./support/gen.js";
import { collectStrings, countChangedStrings, keyOrders } from "./support/inspect.js";
import { mulberry32 } from "./support/prng.js";

const SEED = 0x47454e31; // fixed, so a failure repeats
const CASES = 256;

function generate(seed: number): PreimageInput[] {
  const rng = mulberry32(seed);
  return Array.from({ length: CASES }, () => genPreimage(rng));
}

/** JSON text with every object's keys sorted: equal for equal content. */
function stable(value: unknown): string {
  if (Array.isArray(value)) return `[${(value as unknown[]).map(stable).join(",")}]`;
  if (typeof value === "object" && value !== null) {
    const record = value as Record<string, unknown>;
    const parts = Object.keys(record)
      .sort()
      .map((key) => `${JSON.stringify(key)}:${stable(record[key])}`);
    return `{${parts.join(",")}}`;
  }
  return JSON.stringify(value);
}

function hasLoneSurrogate(s: string): boolean {
  for (let i = 0; i < s.length; i++) {
    const unit = s.charCodeAt(i);
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = s.charCodeAt(i + 1);
      if (!(next >= 0xdc00 && next <= 0xdfff)) return true;
      i++;
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      return true;
    }
  }
  return false;
}

function depth(value: Json): number {
  if (Array.isArray(value)) return 1 + Math.max(0, ...value.map(depth));
  if (typeof value === "object" && value !== null) {
    return 1 + Math.max(0, ...Object.values(value).map(depth));
  }
  return 0;
}

describe("genPreimage", () => {
  // proves HTS-9
  it("makes at least 50 distinct values over 256 cases (HTS-9.1)", () => {
    const values = generate(SEED);
    const distinct = new Set(values.map((v) => JSON.stringify(v))).size;
    expect(distinct, `seed=${SEED} distinct of ${CASES}`).toBeGreaterThanOrEqual(50);
  });

  it("covers both ops, a null reason and header integers above 2^32", () => {
    const values = generate(SEED);
    const where = `seed=${SEED}`;
    expect(
      values.some((v) => v.op === "put"),
      `put, ${where}`,
    ).toBe(true);
    expect(
      values.some((v) => v.op === "delete"),
      `delete, ${where}`,
    ).toBe(true);
    expect(
      values.some((v) => v.meta.reason === null),
      `null reason, ${where}`,
    ).toBe(true);
    const big = values.some((v) =>
      [v.v, v.seq, v.block_height, v.version].some((n) => n > 2 ** 32),
    );
    expect(big, `header integer above 2^32, ${where}`).toBe(true);
  });

  it("makes data null for delete and non-null for put", () => {
    generate(SEED).forEach((v, i) => {
      const where = `seed=${SEED} case=${i} op=${v.op}`;
      expect(v.data === null, where).toBe(v.op === "delete");
    });
  });

  it("makes header integers safe, non-negative and never -0", () => {
    generate(SEED).forEach((v, i) => {
      for (const n of [v.v, v.seq, v.block_height, v.version]) {
        const where = `seed=${SEED} case=${i} value=${n}`;
        expect(Number.isSafeInteger(n), where).toBe(true);
        expect(n >= 0 && !Object.is(n, -0), where).toBe(true);
      }
    });
  });

  it("is accepted by canonicalPreimage and has no lone surrogate (256 cases)", () => {
    generate(SEED).forEach((v, i) => {
      const where = `seed=${SEED} case=${i}`;
      expect(() => canonicalPreimage(v), where).not.toThrow();
      expect(collectStrings(v).some(hasLoneSurrogate), `lone surrogate, ${where}`).toBe(false);
    });
  });

  it("builds data from strings, safe integers, booleans, null, objects and arrays", () => {
    const seen = new Set<string>();
    let deepest = 0;
    const visit = (node: Json, parent: string | null, where: string): void => {
      let kind: string;
      if (typeof node === "string") kind = "string";
      else if (typeof node === "number") {
        expect(Number.isSafeInteger(node) && !Object.is(node, -0), `${where} number ${node}`).toBe(
          true,
        );
        kind = "integer";
      } else if (typeof node === "boolean") kind = "boolean";
      else if (node === null) kind = "null";
      else if (Array.isArray(node)) kind = "array";
      else kind = "object";
      seen.add(kind);
      if (parent !== null) seen.add(`${parent}>${kind}`);
      if (Array.isArray(node)) for (const item of node) visit(item, kind, where);
      else if (typeof node === "object" && node !== null) {
        for (const item of Object.values(node)) visit(item, kind, where);
      }
    };
    generate(SEED).forEach((v, i) => {
      if (v.data === null) return;
      const where = `seed=${SEED} case=${i}`;
      const d = depth(v.data);
      expect(d, `depth, ${where}`).toBeLessThanOrEqual(4);
      deepest = Math.max(deepest, d);
      visit(v.data, null, where);
    });
    const where = `seed=${SEED}`;
    for (const kind of ["string", "integer", "boolean", "null", "object", "array"]) {
      expect(seen.has(kind), `${kind} appears, ${where}`).toBe(true);
    }
    for (const nested of ["object>object", "object>array", "array>object"]) {
      expect(seen.has(nested), `${nested} appears, ${where}`).toBe(true);
    }
    expect(deepest, `deepest nesting, ${where}`).toBe(4);
  });
});

describe("toNfd", () => {
  it("changes some string or key in at least half of 256 cases", () => {
    let changedCases = 0;
    generate(SEED).forEach((v, i) => {
      const converted = toNfd(v);
      const changed = countChangedStrings(v, converted); // throws if shapes differ
      if (changed > 0) changedCases++;
      for (const s of collectStrings(converted)) {
        expect(s === s.normalize("NFD"), `not NFD, seed=${SEED} case=${i}`).toBe(true);
      }
    });
    expect(changedCases, `seed=${SEED} cases changed of ${CASES}`).toBeGreaterThanOrEqual(
      CASES / 2,
    );
  });

  it("leaves integers, booleans, null, op and document_id alone and keeps the input", () => {
    generate(SEED).forEach((v, i) => {
      const before = JSON.stringify(v);
      const converted = toNfd(v);
      const where = `seed=${SEED} case=${i}`;
      expect(JSON.stringify(v), `input unchanged, ${where}`).toBe(before);
      expect(
        [converted.v, converted.seq, converted.block_height, converted.version],
        where,
      ).toEqual([v.v, v.seq, v.block_height, v.version]);
      expect(converted.op, where).toBe(v.op);
      expect(converted.document_id, where).toBe(v.document_id);
      expect(converted.meta.reason === null, where).toBe(v.meta.reason === null);
      expect(converted.data === null, where).toBe(v.data === null);
    });
  });

  it("changes a known string and nothing else in a small example", () => {
    const base = genPreimage(mulberry32(SEED));
    const input: PreimageInput = {
      ...base,
      ledger: "caf\u00e9",
      table: "plain",
      op: "put",
      data: { "\u00c5": ["e\u0301", 7, true, null] },
    };
    const converted = toNfd(input);
    expect(converted.ledger).toBe("cafe\u0301");
    expect(converted.table).toBe("plain");
    expect(converted.data).toEqual({ "A\u030a": ["e\u0301", 7, true, null] });
  });
});

describe("shuffleKeys", () => {
  it("reorders keys in nearly every case, keeping content and array order (256 cases)", () => {
    const values = generate(SEED);
    const rng = mulberry32(SEED + 1);
    let topChanged = 0;
    let dataChanged = 0;
    values.forEach((v, i) => {
      const before = JSON.stringify(v);
      const shuffledValue = shuffleKeys(v, rng);
      const where = `seed=${SEED + 1} case=${i}`;
      expect(JSON.stringify(v), `input unchanged, ${where}`).toBe(before);
      expect(stable(shuffledValue), `same content, ${where}`).toBe(stable(v));

      const a = keyOrders(v);
      const b = keyOrders(shuffledValue);
      expect([...b.keys()].sort(), `same objects, ${where}`).toEqual([...a.keys()].sort());
      let dataThisCase = false;
      for (const [path, keys] of a) {
        const other = b.get(path) as string[];
        expect([...other].sort(), `same key set at ${path}, ${where}`).toEqual([...keys].sort());
        const differs = other.join("\u0000") !== keys.join("\u0000");
        if (path === "[]" && differs) topChanged++;
        if (path.startsWith('[".data"') && differs) dataThisCase = true;
      }
      if (dataThisCase) dataChanged++;
    });
    expect(
      topChanged,
      `seed=${SEED + 1} top-level order changed of ${CASES}`,
    ).toBeGreaterThanOrEqual(250);
    expect(dataChanged, `seed=${SEED + 1} data order changed of ${CASES}`).toBeGreaterThanOrEqual(
      20,
    );
  });
});
