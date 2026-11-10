import { isHex64 } from "./hex.js";

/** The part of an inclusion proof that failed to check. */
export type FailedPart = "leaf" | "path node" | "root";

export interface MismatchInput {
  revisionLeaf: string;
  proofLeaf: string;
  path: readonly string[];
  root: string;
  proofTreeSize: number;
  digestTreeSize: number;
}

/**
 * Names the part that can be blamed before any hashing (C3.2, C3.4, C3.5).
 * First failure wins: format, then leaf match, then tree size.
 * Returns null when these checks pass and the inclusion check decides.
 */
export function findMismatch(input: MismatchInput): FailedPart | null {
  if (!isHex64(input.revisionLeaf) || !isHex64(input.proofLeaf)) return "leaf";
  if (input.path.some((node) => !isHex64(node))) return "path node";
  if (!isHex64(input.root)) return "root";
  if (input.revisionLeaf.toLowerCase() !== input.proofLeaf.toLowerCase()) return "leaf";
  if (input.proofTreeSize !== input.digestTreeSize) return "root";
  return null;
}

/** Sentence for the failed state; the part is always named. */
export function failedMessage(part: FailedPart): string {
  if (part === "leaf") return "Verification failed: the leaf hash does not match.";
  if (part === "path node") return "Verification failed: a path node is not valid.";
  return "Verification failed: the computed root does not match the digest root.";
}
