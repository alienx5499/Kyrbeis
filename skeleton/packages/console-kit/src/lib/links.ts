import { isHex64 } from "./hex.js";

/** Link to a Bitcoin block on mempool.space, or null when the hash is not 64 hex characters. */
export function blockUrl(hash: string): string | null {
  return isHex64(hash) ? `https://mempool.space/block/${hash}` : null;
}
