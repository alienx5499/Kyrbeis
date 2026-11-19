import { splitMinor } from "@kyrbeis/console-kit";

/** Formats a paisa integer string as rupees with Indian grouping; other text is shown unchanged. */
export function formatInr(paisa: string): string {
  const parts = splitMinor(paisa);
  if (parts === null) return paisa;
  const head = parts.major.slice(0, -3);
  const tail = parts.major.slice(-3);
  const pairs: string[] = [];
  for (let end = head.length; end > 0; end -= 2) {
    pairs.unshift(head.slice(Math.max(0, end - 2), end));
  }
  const whole = [...pairs, tail].join(",");
  return `${parts.negative ? "-" : ""}₹${whole}.${parts.minor}`;
}
