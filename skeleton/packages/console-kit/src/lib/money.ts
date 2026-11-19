export interface MinorParts {
  negative: boolean;
  /** Whole units, at least one digit, no leading zeros. */
  major: string;
  /** Exactly two digits. */
  minor: string;
}

/** Splits an integer string of minor units (paisa, pence); null for anything else. Minus zero has no sign. */
export function splitMinor(amount: string): MinorParts | null {
  if (!/^-?\d+$/.test(amount)) return null;
  const negative = amount.startsWith("-");
  const digits = (negative ? amount.slice(1) : amount).replace(/^0+(?=\d)/, "").padStart(3, "0");
  return {
    negative: negative && !/^0+$/.test(digits),
    major: digits.slice(0, -2),
    minor: digits.slice(-2),
  };
}
