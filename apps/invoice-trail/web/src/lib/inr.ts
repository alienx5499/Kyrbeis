/** Formats a paisa integer string (optional leading minus) as rupees with Indian grouping. */
export function formatInr(paisa: string): string {
  if (!/^-?\d+$/.test(paisa)) throw new Error("malformed paisa amount");
  const negative = paisa.startsWith("-");
  const digits = (negative ? paisa.slice(1) : paisa).replace(/^0+(?=\d)/, "").padStart(3, "0");
  const rupees = digits.slice(0, -2);
  const fraction = digits.slice(-2);
  const head = rupees.slice(0, -3);
  const tail = rupees.slice(-3);
  const pairs: string[] = [];
  for (let end = head.length; end > 0; end -= 2) {
    pairs.unshift(head.slice(Math.max(0, end - 2), end));
  }
  const whole = [...pairs, tail].join(",");
  const isZero = /^0+$/.test(digits);
  return `${negative && !isZero ? "-" : ""}₹${whole}.${fraction}`;
}
