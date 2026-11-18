// Response types mirroring skeleton/crates/kyrbeis-api/src/json, field for field.
// Hashes are lowercase hex strings; u64 fields are numbers.

// json/digest.rs
export interface DigestJson {
  id: string;
  tip_seq: number;
  tree_size: number;
  root: string;
  issued_at: string;
}

// json/proof.rs
export interface InclusionJson {
  leaf_index: number;
  tree_size: number;
  leaf_hash: string;
  path: string[];
}

// json/head.rs
export interface HeadJson {
  version: number;
  seq: number;
  leaf_hash: string;
  inclusion: InclusionJson;
}

// json/proof.rs
export interface ConsistencyJson {
  old_size: number;
  new_size: number;
  path: string[];
}

// json/revision.rs (null when the stored bytes are not JSON)
export type RevisionCanonical =
  | ({
      meta?: { actor: string; reason: string | null; at: string };
    } & Record<string, unknown>)
  | null;

// json/revision.rs
export interface RevisionJson {
  seq: number;
  table: string;
  document_id: string;
  version: number;
  deleted: boolean;
  superseded: boolean;
  leaf_hash: string;
  canonical: RevisionCanonical;
}

// json/anchor.rs
export interface AnchorBase {
  digest_id: string;
  ledger: string;
  root: string;
  version: number;
  attempts: number;
  requested_at: number;
  submitted_at: number | null;
}

// json/anchor.rs: the three confirmed-only fields exist only when state is "confirmed".
export type AnchorJson =
  | (AnchorBase & { state: "requested" | "pending" | "failed" })
  | (AnchorBase & {
      state: "confirmed";
      bitcoin_height: number;
      bitcoin_block_hash: string;
      proof_hex: string;
    });

// json/report.rs
export type FindingJson =
  | {
      kind: "revision_altered";
      seq: number;
      table: string;
      document_id: string;
      version: number;
      expected_leaf: string;
      actual_leaf: string;
    }
  | { kind: "revision_missing"; seq: number }
  | { kind: "revision_injected"; seq: number }
  | { kind: "digest_mismatch"; digest_id: string; expected_root: string; actual_root: string }
  | { kind: "digest_missing"; tree_size: number }
  | { kind: "tip_regressed"; mirrored_size: number; stored_size: number }
  | { kind: "anchor_mismatch"; digest_id: string; bitcoin_height: number }
  | { kind: "anchor_missing"; digest_id: string }
  | { kind: "revision_undecodable"; seq: number };

// json/report.rs
export interface IncompleteJson {
  digest_id: string;
  bitcoin_height: number;
  reason: "headers_disagree" | "headers_unavailable" | "header_not_found";
}

// json/report.rs
export interface ReportJson {
  findings: FindingJson[];
  incomplete: IncompleteJson[];
  truncated: boolean;
  clean: boolean;
  complete: boolean;
}
