import { HashError } from "./errors.js";

const LIMIT = 2 ** 53;

/**
 * The decimal text of a safe integer (HTS-4.1 to 4.3). Non-integers, NaN,
 * infinities and negative zero fail before the range test.
 */
export function integerText(n: number): string {
  if (!Number.isInteger(n) || Object.is(n, -0)) {
    throw new HashError("FloatNotAllowed", "numbers must be integers");
  }
  if (Math.abs(n) >= LIMIT) {
    throw new HashError("IntegerOutOfRange", "integer must be below 2^53");
  }
  return String(n);
}
