/** Id of the Index_Document of a financial year: SHA-256 of `index|<fy>`, first 16 bytes, 8-4-4-4-12. */
export async function indexId(fy: number): Promise<string> {
  const bytes = new TextEncoder().encode(`index|${fy}`);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
  const hex = Array.from(digest.slice(0, 16), (b) => b.toString(16).padStart(2, "0")).join("");
  return [
    hex.slice(0, 8),
    hex.slice(8, 12),
    hex.slice(12, 16),
    hex.slice(16, 20),
    hex.slice(20, 32),
  ].join("-");
}
