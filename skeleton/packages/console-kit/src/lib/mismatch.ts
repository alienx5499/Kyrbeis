/** The part of an inclusion proof that failed to check. */
export type FailedPart = "leaf" | "path node" | "root";

/** Sentence for the failed state; the part is always named. */
export function failedMessage(part: FailedPart): string {
  if (part === "leaf") return "Verification failed: the leaf hash does not match.";
  if (part === "path node") return "Verification failed: a path node is not valid.";
  return "Verification failed: the computed root does not match the digest root.";
}
