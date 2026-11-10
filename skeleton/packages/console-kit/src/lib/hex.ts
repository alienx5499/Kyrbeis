const HEX64 = /^[0-9a-fA-F]{64}$/;
const HEX_EVEN = /^(?:[0-9a-fA-F]{2})*$/;

/** True for exactly 64 hex characters, either case, no prefix or padding. */
export function isHex64(value: string): boolean {
  return HEX64.test(value);
}

/** Decodes an even-length hex string, or returns null when it is not valid hex. */
export function safeFromHex(value: string): Uint8Array | null {
  if (!HEX_EVEN.test(value)) return null;
  const out = new Uint8Array(value.length / 2);
  for (let i = 0; i < out.length; i += 1) {
    out[i] = Number.parseInt(value.slice(i * 2, i * 2 + 2), 16);
  }
  return out;
}
