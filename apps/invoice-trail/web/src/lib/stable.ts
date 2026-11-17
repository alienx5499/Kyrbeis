/**
 * JSON text with sorted keys, so equal data compares equal whatever the key order.
 * A copy of `stable` in the verifier's check.ts; the verifier stays standalone.
 */
export function stable(x: unknown): string {
  if (Array.isArray(x)) return `[${x.map(stable).join(",")}]`;
  if (typeof x === "object" && x !== null) {
    const o = x as Record<string, unknown>;
    const keys = Object.keys(o).sort();
    return `{${keys.map((k) => `${JSON.stringify(k)}:${stable(o[k])}`).join(",")}}`;
  }
  return JSON.stringify(x) ?? "null";
}
