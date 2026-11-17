// Pure offline check of an invoice-trail bundle (I11.2 to I11.5). No IO, no network.

import type { DigestInfo, Obj } from "./revision.js";
import { isObj, orderReason, revisionReason } from "./revision.js";
import type { BundleResult, RevisionResult } from "./types.js";

export type { BundleResult, RevisionResult } from "./types.js";

/** JSON text with sorted keys, so equal data compares equal whatever the key order. */
function stable(x: unknown): string {
  if (Array.isArray(x)) return `[${x.map(stable).join(",")}]`;
  if (isObj(x)) {
    const keys = Object.keys(x).sort();
    return `{${keys.map((k) => `${JSON.stringify(k)}:${stable(x[k])}`).join(",")}}`;
  }
  return JSON.stringify(x) ?? "null";
}

function readDigest(d: unknown): DigestInfo | null {
  if (!isObj(d)) return null;
  const ok =
    typeof d.root === "string" &&
    Number.isSafeInteger(d.tip_seq) &&
    Number.isSafeInteger(d.tree_size);
  return ok ? (d as unknown as DigestInfo) : null;
}

function reject(error: string): BundleResult {
  return { ok: false, bundleErrors: [error], revisions: [], anchor: null };
}

export async function verifyBundle(input: unknown): Promise<BundleResult> {
  if (!isObj(input) || input.format !== "invoice-trail-bundle") {
    return reject("not an invoice-trail bundle");
  }
  if (input.version !== 1) return reject(`unsupported bundle version ${String(input.version)}`);
  if (!Array.isArray(input.revisions) || input.revisions.length === 0) {
    return reject("bundle holds no revisions");
  }
  const bundleErrors: string[] = [];
  const digest = readDigest(input.digest);
  if (!digest) bundleErrors.push("bundle has no usable digest");

  const results: RevisionResult[] = [];
  let prevSeq: number | null = null;
  for (const [index, item] of input.revisions.entries()) {
    const rev: Obj = isObj(item) ? item : {};
    const reason =
      orderReason(rev, index, prevSeq) ?? (await revisionReason(rev, input.document_id, digest));
    const seq = typeof rev.seq === "number" ? rev.seq : null;
    const version = typeof rev.version === "number" ? rev.version : null;
    results.push(
      reason ? { seq, version, status: "failed", reason } : { seq, version, status: "verified" },
    );
    if (seq !== null) prevSeq = seq;
  }

  const newest = input.revisions[input.revisions.length - 1];
  const data = isObj(newest) && isObj(newest.canonical) ? newest.canonical.data : undefined;
  if (stable(input.current) !== stable(data)) {
    bundleErrors.push("current differs from the newest revision's data");
  }
  const ok = bundleErrors.length === 0 && results.every((r) => r.status === "verified");
  return { ok, bundleErrors, revisions: results, anchor: input.anchor ?? null };
}
