/** XOR one byte of a lowercase hex string; offset wraps, mask is forced into 1..255. */
export function flipHexByte(hex: string, offset: number, mask: number): string {
  const bytes = hex.length / 2;
  const at = ((offset % bytes) + bytes) % bytes;
  const m = ((mask - 1) % 255) + 1;
  const value = Number.parseInt(hex.slice(at * 2, at * 2 + 2), 16) ^ m;
  return hex.slice(0, at * 2) + value.toString(16).padStart(2, "0") + hex.slice(at * 2 + 2);
}
