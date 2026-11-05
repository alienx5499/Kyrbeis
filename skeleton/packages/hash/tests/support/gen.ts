// Generators and transformations for the seeded property tests (design:
// "Generator (gen.ts)" and "Transformations"). Everything is driven by a seeded
// `Rng`, so a failing case repeats. This file only imports types from src.

import type { Json, Meta, PreimageInput } from "../../src/index.js";
import { int, pick, safeInt, type Rng } from "./prng.js";

const MAX_DEPTH = 4;
const MAX_SAFE = Number.MAX_SAFE_INTEGER;

/**
 * Building blocks for strings and keys. Every item is well formed (no lone
 * surrogate). No item is all digits, so no generated key looks like an array
 * index, which JavaScript would sort ahead of other keys regardless of the
 * order they were inserted in.
 */
export const STRING_POOL: readonly string[] = [
  "",
  "a",
  "kyrbeis",
  "Z9",
  "x y",
  "2026-10-31T00:00:00Z",
  '"',
  "\\",
  "\t",
  "\n",
  "\u001f",
  "/",
  "\u00e9", // precomposed e acute
  "e\u0301", // e + combining acute
  "\u00c5", // precomposed A ring
  "A\u030a", // A + combining ring
  "\u1e0b\u0323", // composed d dot above + dot below: NFD reorders marks
  "\u{D55C}", // Hangul syllable: NFD splits it into jamo
  "\u0928\u092e\u0938\u094d\u0924\u0947", // Devanagari
  "\u{1F600}", // above U+E000 in code points, below it in UTF-16
  "\u{E000}",
];

/** A string made of 0 to 4 pool items. */
export function genString(rng: Rng): string {
  let out = "";
  const parts = int(rng, 0, 4);
  for (let i = 0; i < parts; i++) {
    out += pick(rng, STRING_POOL);
  }
  return out;
}

/** A safe integer, never -0 and never a float. */
function genInteger(rng: Rng): number {
  const r = rng();
  let n: number;
  if (r < 0.7) {
    n = int(rng, -1000, 1000);
  } else if (r < 0.85) {
    n = (rng() < 0.5 ? -1 : 1) * safeInt(rng, 0, MAX_SAFE);
  } else {
    n = pick(rng, [MAX_SAFE, -MAX_SAFE, 0, 1, -1]);
  }
  return n === 0 ? 0 : n;
}

function genScalar(rng: Rng): Json {
  const r = rng();
  if (r < 0.4) return genString(rng);
  if (r < 0.7) return genInteger(rng);
  if (r < 0.85) return rng() < 0.5;
  return null;
}

/** A child of a container at `level`: a scalar, or a deeper container. */
function genChild(rng: Rng, level: number): Json {
  return level < MAX_DEPTH && rng() < 0.35 ? genContainer(rng, level + 1) : genScalar(rng);
}

/**
 * An object (70%) or an array (30%) at nesting `level` (1 = the root of
 * `data`). Object keys are de-duplicated by their NFC form, so the result is
 * always accepted by the canonical writer.
 */
function genContainer(rng: Rng, level: number): Json {
  const size = int(rng, 0, 4);
  if (rng() < 0.3) {
    const items: Json[] = [];
    for (let i = 0; i < size; i++) {
      items.push(genChild(rng, level));
    }
    return items;
  }
  const object: { [key: string]: Json } = {};
  const seen = new Set<string>();
  for (let i = 0; i < size; i++) {
    const key = genString(rng);
    const nfc = key.normalize("NFC");
    if (seen.has(nfc)) continue;
    seen.add(nfc);
    object[key] = genChild(rng, level);
  }
  return object;
}

function genUuid(rng: Rng): string {
  let hex = "";
  for (let i = 0; i < 32; i++) {
    hex += int(rng, 0, 15).toString(16);
  }
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/** Mostly small and non-negative, sometimes up to `max` (2^53 - 1 by default). */
function genHeaderInt(rng: Rng, max = MAX_SAFE): number {
  return rng() < 0.85 ? int(rng, 0, 1000) : safeInt(rng, 0, max);
}

function genMeta(rng: Rng): Meta {
  return {
    actor: genString(rng),
    reason: rng() < 0.3 ? null : genString(rng),
    at: genString(rng),
  };
}

/** A valid `PreimageInput`: `op` first, then `data` to match it. */
export function genPreimage(rng: Rng): PreimageInput {
  const op: PreimageInput["op"] = rng() < 0.75 ? "put" : "delete";
  const data = op === "delete" ? null : genContainer(rng, 1);
  return {
    v: genHeaderInt(rng, 2 ** 32 - 1), // Rust's v is a u32
    ledger: genString(rng),
    seq: genHeaderInt(rng),
    block_height: genHeaderInt(rng),
    table: genString(rng),
    document_id: genUuid(rng),
    version: genHeaderInt(rng),
    op,
    meta: genMeta(rng),
    data,
  };
}

// ---------------------------------------------------------------- shuffleKeys

/** Fisher-Yates on a copy. */
function shuffled<T>(rng: Rng, items: readonly T[]): T[] {
  const out = [...items];
  for (let i = out.length - 1; i > 0; i--) {
    const j = int(rng, 0, i);
    const a = out[i] as T;
    const b = out[j] as T;
    out[i] = b;
    out[j] = a;
  }
  return out;
}

function shuffleJson(value: Json, rng: Rng): Json {
  if (Array.isArray(value)) {
    return value.map((item) => shuffleJson(item, rng));
  }
  if (typeof value === "object" && value !== null) {
    const out: { [key: string]: Json } = {};
    for (const key of shuffled(rng, Object.keys(value))) {
      out[key] = shuffleJson(value[key] as Json, rng);
    }
    return out;
  }
  return value;
}

/**
 * Rebuilds every object (the ten top-level fields, `meta`, and every object
 * inside `data`) with its keys inserted in a Fisher-Yates order. Arrays keep
 * their order. The input is not changed.
 */
export function shuffleKeys(input: PreimageInput, rng: Rng): PreimageInput {
  const fields = input as unknown as Record<string, unknown>;
  const meta = input.meta as unknown as Record<string, unknown>;
  const out: Record<string, unknown> = {};
  for (const key of shuffled(rng, Object.keys(fields))) {
    if (key === "meta") {
      const shuffledMeta: Record<string, unknown> = {};
      for (const metaKey of shuffled(rng, Object.keys(meta))) {
        shuffledMeta[metaKey] = meta[metaKey];
      }
      out[key] = shuffledMeta;
    } else if (key === "data") {
      out[key] = input.data === null ? null : shuffleJson(input.data, rng);
    } else {
      out[key] = fields[key];
    }
  }
  return out as unknown as PreimageInput;
}

// ---------------------------------------------------------------------- toNfd

function nfd(s: string): string {
  return s.normalize("NFD");
}

function nfdJson(value: Json): Json {
  if (typeof value === "string") return nfd(value);
  if (Array.isArray(value)) return value.map(nfdJson);
  if (typeof value === "object" && value !== null) {
    const out: { [key: string]: Json } = {};
    for (const key of Object.keys(value)) {
      out[nfd(key)] = nfdJson(value[key] as Json);
    }
    return out;
  }
  return value;
}

/**
 * Rebuilds every string field and every key and string inside `data` in NFD.
 * Integers, booleans and null are untouched; `document_id` and `op` are ASCII,
 * so they stay the same. The input is not changed.
 */
export function toNfd(input: PreimageInput): PreimageInput {
  return {
    v: input.v,
    ledger: nfd(input.ledger),
    seq: input.seq,
    block_height: input.block_height,
    table: nfd(input.table),
    document_id: input.document_id,
    version: input.version,
    op: input.op,
    meta: {
      actor: nfd(input.meta.actor),
      reason: input.meta.reason === null ? null : nfd(input.meta.reason),
      at: nfd(input.meta.at),
    },
    data: input.data === null ? null : nfdJson(input.data),
  };
}

