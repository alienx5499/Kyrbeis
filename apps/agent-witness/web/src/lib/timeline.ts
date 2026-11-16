import type { RevisionJson } from "@kyrbeis/console-kit";
import { MAX_CONCURRENT } from "./limit.js";

export const INDEX_ID = "00000000-0000-0000-0000-000000000001";
export const DEFAULT_LEDGER = "witness";
export { MAX_CONCURRENT };

/** Returns the document data of a revision: the `data` member of its canonical body. */
export function revisionData(rev: RevisionJson): unknown {
  const canonical = rev.canonical;
  if (typeof canonical !== "object" || canonical === null) {
    throw new Error("malformed revision: canonical");
  }
  return (canonical as Record<string, unknown>)["data"];
}
