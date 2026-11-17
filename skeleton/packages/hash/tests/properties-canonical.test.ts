// Seeded property tests of the canonical writer (design: Properties 2 and 3).
// Property 2 (key order) and Property 3 (Unicode form) live in this file.

import { describe, expect, it } from "vitest";
import type { Json, PreimageInput } from "../src/index.js";
import { canonicalPreimage, leafHash, toHex } from "../src/index.js";
import { genPreimage, shuffleKeys, toNfd } from "./support/gen.js";
import { countChangedStrings, keyOrders } from "./support/inspect.js";
import { mulberry32, type Rng } from "./support/prng.js";

const CASES = 256;

/** True when some object in `b` lists its keys in another order than in `a`. */
function orderDiffers(a: PreimageInput, b: PreimageInput): boolean {
  const left = keyOrders(a);
  const right = keyOrders(b);
  for (const [path, keys] of left) {
    const other = right.get(path);
    if (other === undefined || other.join("\u0000") !== keys.join("\u0000")) return true;
  }
  return false;
}

describe("Property 2: canonical bytes ignore key order", () => {
  const SEED = 0x6b657931; // generator stream, fixed so a failure repeats
  const SHUFFLE_SEED = 0x73687531; // second stream, used only to shuffle keys
  const SHUFFLES = 3;

  // proves HTS-3
  it(`gives the same bytes and leaf hash for ${CASES} inputs, each shuffled ${SHUFFLES} times`, async () => {
    const rng = mulberry32(SEED);
    const shuffleRng = mulberry32(SHUFFLE_SEED);
    let casesWithNewOrder = 0;
    let shufflesWithNewOrder = 0;

    for (let i = 0; i < CASES; i++) {
      const input = genPreimage(rng);
      const where = `seed=${SEED} shuffle_seed=${SHUFFLE_SEED} case=${i}`;
      const bytes = canonicalPreimage(input);
      const bytesHex = toHex(bytes);
      const leafHex = toHex(await leafHash(bytes));
      let anyNewOrder = false;

      for (let s = 0; s < SHUFFLES; s++) {
        const shuffled = shuffleKeys(input, shuffleRng);
        const label = `${where} shuffle=${s}`;
        const shuffledBytes = canonicalPreimage(shuffled);

        expect(toHex(shuffledBytes), `canonical bytes, ${label}`).toBe(bytesHex);
        expect(toHex(await leafHash(shuffledBytes)), `leaf hash, ${label}`).toBe(leafHex);

        if (orderDiffers(input, shuffled)) {
          anyNewOrder = true;
          shufflesWithNewOrder++;
        }
      }
      if (anyNewOrder) casesWithNewOrder++;
    }

    // Not vacuous: the shuffles really changed the key order of the inputs.
    const total = CASES * SHUFFLES;
    expect(
      casesWithNewOrder,
      `seed=${SEED} shuffle_seed=${SHUFFLE_SEED} cases with a new key order, of ${CASES}`,
    ).toBeGreaterThanOrEqual(Math.ceil(CASES * 0.9));
    expect(
      shufflesWithNewOrder,
      `seed=${SEED} shuffle_seed=${SHUFFLE_SEED} shuffles with a new key order, of ${total}`,
    ).toBeGreaterThanOrEqual(Math.ceil(total * 0.9));
  });
});

// ------------------------------------------------------------------ Property 3

/** Each string or key becomes NFC or NFD, chosen at random. */
function mixForm(s: string, rng: Rng): string {
  return rng() < 0.5 ? s.normalize("NFC") : s.normalize("NFD");
}

function mixJson(value: Json, rng: Rng): Json {
  if (typeof value === "string") return mixForm(value, rng);
  if (Array.isArray(value)) return value.map((item) => mixJson(item, rng));
  if (typeof value === "object" && value !== null) {
    const out: { [key: string]: Json } = {};
    for (const key of Object.keys(value)) {
      // Keys that differ after NFC also differ after NFD, so none collide here.
      out[mixForm(key, rng)] = mixJson(value[key] as Json, rng);
    }
    return out;
  }
  return value;
}

/** Rebuilds `input` with every string and key in a randomly chosen form. */
function toMixedForm(input: PreimageInput, rng: Rng): PreimageInput {
  return {
    ...input,
    ledger: mixForm(input.ledger, rng),
    table: mixForm(input.table, rng),
    meta: {
      actor: mixForm(input.meta.actor, rng),
      reason: input.meta.reason === null ? null : mixForm(input.meta.reason, rng),
      at: mixForm(input.meta.at, rng),
    },
    data: input.data === null ? null : mixJson(input.data, rng),
  };
}

describe("Property 3: leaf hash ignores Unicode form", () => {
  const SEED = 0x6e666431; // generator stream, fixed so a failure repeats
  const MIX_SEED = 0x6d697831; // second stream, used only to pick NFC or NFD

  // proves HTS-3
  it(`gives the same bytes and leaf hash in NFD and in mixed form for ${CASES} inputs`, async () => {
    const rng = mulberry32(SEED);
    const mixRng = mulberry32(MIX_SEED);
    let nfdChanged = 0;
    let mixedChanged = 0;

    for (let i = 0; i < CASES; i++) {
      const input = genPreimage(rng);
      const where = `seed=${SEED} mix_seed=${MIX_SEED} case=${i}`;
      const bytesHex = toHex(canonicalPreimage(input));
      const leafHex = toHex(await leafHash(canonicalPreimage(input)));

      const decomposed = toNfd(input);
      const decomposedBytes = canonicalPreimage(decomposed);
      expect(toHex(decomposedBytes), `canonical bytes, NFD, ${where}`).toBe(bytesHex);
      expect(toHex(await leafHash(decomposedBytes)), `leaf hash, NFD, ${where}`).toBe(leafHex);
      if (countChangedStrings(input, decomposed) > 0) nfdChanged++;

      const mixed = toMixedForm(input, mixRng);
      const mixedBytes = canonicalPreimage(mixed);
      expect(toHex(mixedBytes), `canonical bytes, mixed form, ${where}`).toBe(bytesHex);
      expect(toHex(await leafHash(mixedBytes)), `leaf hash, mixed form, ${where}`).toBe(leafHex);
      if (countChangedStrings(input, mixed) > 0) mixedChanged++;
    }

    // Not vacuous: the transformations really changed strings or keys.
    expect(
      nfdChanged,
      `seed=${SEED} cases where NFD changed a string, of ${CASES}`,
    ).toBeGreaterThanOrEqual(Math.ceil(CASES * 0.75));
    expect(
      mixedChanged,
      `seed=${SEED} mix_seed=${MIX_SEED} cases where mixed form changed a string, of ${CASES}`,
    ).toBeGreaterThanOrEqual(Math.ceil(CASES * 0.5));
  });

  it("gives one leaf hash for decomposed and precomposed e acute in ledger, key and value", async () => {
    const precomposed = "caf\u00e9";
    const decomposed = "cafe\u0301";
    const base: PreimageInput = {
      v: 1,
      ledger: precomposed,
      seq: 7,
      block_height: 3,
      table: "invoices",
      document_id: "0b9d6f4e-1c2a-4d3b-8e5f-6a7b8c9d0e1f",
      version: 2,
      op: "put",
      meta: { actor: "ca", reason: null, at: "2026-10-31T00:00:00Z" },
      data: { [precomposed]: precomposed },
    };
    const other: PreimageInput = {
      ...base,
      ledger: decomposed,
      data: { [decomposed]: decomposed },
    };

    // The two inputs really differ before writing.
    expect(base.ledger).not.toBe(other.ledger);
    expect(Object.keys(base.data as object)).not.toEqual(Object.keys(other.data as object));

    const a = canonicalPreimage(base);
    const b = canonicalPreimage(other);
    expect(toHex(b)).toBe(toHex(a));
    expect(toHex(await leafHash(b))).toBe(toHex(await leafHash(a)));

    // The written text holds the precomposed form and not the combining mark.
    const text = new TextDecoder().decode(a);
    expect(text).toContain(`"ledger":"${precomposed}"`);
    expect(text).toContain(`"data":{"${precomposed}":"${precomposed}"}`);
    expect(text).not.toContain("\u0301");
  });
});
