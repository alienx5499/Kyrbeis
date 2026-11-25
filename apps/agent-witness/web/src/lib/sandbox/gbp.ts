import { splitMinor } from "@kyrbeis/console-kit";

/** Formats a pence integer string (optional leading minus) as pounds; other text is shown unchanged. */
export function formatGbp(pence: string): string {
  const parts = splitMinor(pence);
  if (parts === null) return pence;
  const pounds = parts.major.replace(/\B(?=(\d{3})+$)/g, ",");
  return `${parts.negative ? "-" : ""}£${pounds}.${parts.minor}`;
}
