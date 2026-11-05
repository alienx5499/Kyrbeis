// Size arithmetic on plain numbers below 2^53 (decision T3). Parity and halving use
// `%` and `Math.floor`, which are exact for every safe integer. The 32-bit bit
// operators are not used on sizes: they would truncate sizes above 2^32 (HTS-6.8).

/** True for a safe, non-negative integer: the only values accepted as a size or an index. */
export function isSize(x: unknown): x is number {
  return typeof x === "number" && Number.isSafeInteger(x) && x >= 0;
}

/** True when the lowest bit of `x` is set. */
export function isOdd(x: number): boolean {
  return x % 2 === 1;
}

/** `x` shifted right by one bit, rounding down. */
export function half(x: number): number {
  return Math.floor(x / 2);
}

/** True when `x` is 1, 2, 4, 8 and so on. False for 0. */
export function isPowerOfTwo(x: number): boolean {
  if (x < 1) {
    return false;
  }
  let rest = x;
  while (rest > 1 && !isOdd(rest)) {
    rest = half(rest);
  }
  return rest === 1;
}
