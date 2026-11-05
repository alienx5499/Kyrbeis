import { describe, expect, it } from "vitest";
import { fromHex, toHex } from "../src/index.js";
import { bytes, int, mulberry32 } from "./support/prng.js";

const SEED = 0x4b595242; // fixed, so a failure repeats
const CASES = 256;
const MAX_LEN = 64;

/** Expected hex written in the test, so the check does not reuse `toHex`. */
function expectedHex(input: Uint8Array): string {
  const digits = "0123456789abcdef";
  let out = "";
  for (const b of input) {
    out += digits.charAt(b >> 4) + digits.charAt(b & 15);
  }
  return out;
}

describe("Property 1: hex round trip", () => {
  // proves HTS-2
  it("fromHex(toHex(bytes)) equals bytes, and toHex is lowercase (256 cases)", () => {
    const rng = mulberry32(SEED);
    for (let i = 0; i < CASES; i++) {
      // Cases 0 and 1 pin the length bounds; the rest are random in 0..64.
      const length = i === 0 ? 0 : i === 1 ? MAX_LEN : int(rng, 0, MAX_LEN);
      const input = bytes(rng, length);
      const where = `seed=${SEED} case=${i} length=${length}`;

      const hex = toHex(input);
      expect(hex, `toHex length, ${where}`).toHaveLength(length * 2);
      expect(hex, `toHex is lowercase hex, ${where}`).toMatch(/^[0-9a-f]*$/);
      expect(hex, `toHex digits, ${where}`).toBe(expectedHex(input));

      const back = fromHex(hex);
      expect(back, `fromHex returns Uint8Array, ${where}`).toBeInstanceOf(Uint8Array);
      expect(Array.from(back), `round trip, ${where}`).toEqual(Array.from(input));
    }
  });

  // proves HTS-2
  it("fromHex accepts uppercase digits and decodes the same bytes (256 cases)", () => {
    const rng = mulberry32(SEED + 1);
    for (let i = 0; i < CASES; i++) {
      const input = bytes(rng, int(rng, 0, MAX_LEN));
      const where = `seed=${SEED + 1} case=${i} length=${input.length}`;
      const back = fromHex(toHex(input).toUpperCase());
      expect(Array.from(back), `uppercase decode, ${where}`).toEqual(Array.from(input));
    }
  });
});
