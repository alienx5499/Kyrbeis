import type { FindingJson, IncompleteJson } from "../api-types.js";

/** One plain-words sentence per Finding_Kind, built from its fields (C6.2, C6.3). */
export function describeFinding(finding: FindingJson): string {
  switch (finding.kind) {
    case "revision_altered":
      return `Revision ${finding.seq} was altered: version ${finding.version} of document ${finding.document_id} in table ${finding.table} no longer matches its stored fingerprint.`;
    case "revision_missing":
      return `Revision ${finding.seq} is missing from the journal.`;
    case "revision_injected":
      return `Revision ${finding.seq} was added to the journal without being covered by any digest.`;
    case "digest_mismatch":
      return `Digest ${finding.digest_id} no longer matches the revisions it covers.`;
    case "digest_missing":
      return `The digest for tree size ${finding.tree_size} is missing.`;
    case "tip_regressed":
      return `The journal went backwards: the public mirror saw ${finding.mirrored_size} revisions but the database holds ${finding.stored_size}.`;
    case "anchor_mismatch":
      return `The anchor for digest ${finding.digest_id} at Bitcoin block ${finding.bitcoin_height} does not match the digest.`;
    case "anchor_missing":
      return `The anchor for digest ${finding.digest_id} is missing.`;
    case "revision_undecodable":
      return `Revision ${finding.seq} is stored in a form that cannot be read, so it cannot be checked.`;
    default:
      return `Unknown finding: ${(finding as { kind: string }).kind}`;
  }
}

const REASONS: Record<IncompleteJson["reason"], string> = {
  headers_disagree: "the two Bitcoin header sources disagree",
  headers_unavailable: "Bitcoin headers were unavailable",
  header_not_found: "the Bitcoin header was not found",
};

/** An incomplete reason in words (C6.6). Unknown reasons are shown as text. */
export function describeIncomplete(item: IncompleteJson): string {
  const why = REASONS[item.reason] ?? `reason ${String(item.reason)}`;
  return `Digest ${item.digest_id} at Bitcoin block ${item.bitcoin_height} could not be checked: ${why}.`;
}
