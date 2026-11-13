// Result shapes of the offline bundle check.

export interface RevisionResult {
  seq: number | null;
  version: number | null;
  status: "verified" | "failed";
  reason?: string;
}

export interface BundleResult {
  /** True only when there are no bundle errors and every revision is verified. */
  ok: boolean;
  /** Problems with the bundle as a whole (format, digest, current copy). */
  bundleErrors: string[];
  revisions: RevisionResult[];
  /** Shown as reported: a state text or the anchor object, with its Bitcoin block when present. */
  anchor: unknown;
}
