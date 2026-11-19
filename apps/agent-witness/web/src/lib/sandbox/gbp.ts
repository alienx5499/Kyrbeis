/** Formats a pence integer string (optional leading minus) as pounds; other text is shown unchanged. */
export function formatGbp(pence: string): string {
  if (!/^-?\d+$/.test(pence)) return pence;
  const negative = pence.startsWith("-");
  const digits = (negative ? pence.slice(1) : pence).replace(/^0+(?=\d)/, "").padStart(3, "0");
  const pounds = digits.slice(0, -2).replace(/\B(?=(\d{3})+$)/g, ",");
  const sign = negative && !/^0+$/.test(digits) ? "-" : "";
  return `${sign}£${pounds}.${digits.slice(-2)}`;
}
