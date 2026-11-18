import { fromHex } from "@kyrbeis/hash";

const HEX64 = /^[0-9a-fA-F]{64}$/;

/** True for exactly 64 hex characters, either case, no prefix or padding. */
export function isHex64(value: string): boolean {
  return HEX64.test(value);
}

/** Decodes an even-length hex string, or returns null when it is not valid hex. */
export function safeFromHex(value: string): Uint8Array | null {
  try {
    return fromHex(value);
  } catch {
    return null;
  }
}
