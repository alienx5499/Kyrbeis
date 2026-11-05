// Seeded pseudo-random helpers for property tests (design: Testing Strategy).
// A fixed seed per test file makes every failure repeat.

/** A function that returns a float in [0, 1). */
export type Rng = () => number;

/** mulberry32: small 32-bit seeded generator. */
export function mulberry32(seed: number): Rng {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Integer in [lo, hi], both ends included. */
export function int(rng: Rng, lo: number, hi: number): number {
  if (!Number.isSafeInteger(lo) || !Number.isSafeInteger(hi) || hi < lo) {
    throw new RangeError(`int: bad range ${lo}..${hi}`);
  }
  return lo + Math.floor(rng() * (hi - lo + 1));
}

/** One element of a non-empty list. */
export function pick<T>(rng: Rng, items: readonly T[]): T {
  const item = items[int(rng, 0, items.length - 1)];
  if (item === undefined) {
    throw new RangeError("pick: empty list");
  }
  return item;
}

/** `n` random bytes. */
export function bytes(rng: Rng, n: number): Uint8Array {
  const out = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    out[i] = int(rng, 0, 255);
  }
  return out;
}

/**
 * Integer in [lo, hi] on safe-integer numbers, for ranges up to 2^53 - 1.
 * Built from two draws of `rng` (64 bits of fraction) and Math arithmetic only,
 * so no 32-bit bit operation touches a size and low bits are not always zero.
 */
export function safeInt(rng: Rng, lo: number, hi: number): number {
  if (!Number.isSafeInteger(lo) || !Number.isSafeInteger(hi) || lo < 0 || hi < lo) {
    throw new RangeError(`safeInt: bad range ${lo}..${hi}`);
  }
  if (hi - lo > Number.MAX_SAFE_INTEGER) {
    throw new RangeError(`safeInt: range ${lo}..${hi} is too wide`);
  }
  const span = hi - lo + 1; // at most 2^53, exact in a double
  const fraction = (Math.floor(rng() * 4294967296) + rng()) / 4294967296;
  return Math.min(hi, lo + Math.floor(fraction * span));
}
