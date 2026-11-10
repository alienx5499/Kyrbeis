import type { DigestJson } from "../api-types.js";

function issuedMs(digest: DigestJson): number {
  const ms = Date.parse(digest.issued_at);
  return Number.isNaN(ms) ? 0 : ms;
}

/** Newest first: by issue time, then by tree size. */
export function newestFirst(digests: readonly DigestJson[]): DigestJson[] {
  return [...digests].sort((a, b) => issuedMs(b) - issuedMs(a) || b.tree_size - a.tree_size);
}

/** The newest digest that covers `seq` (tree_size > seq), or undefined when none does. */
export function defaultDigest(digests: readonly DigestJson[], seq: number): DigestJson | undefined {
  return newestFirst(digests).find((d) => d.tree_size > seq);
}
