/** Any JSON value the canonical writer accepts. Floats are rejected at run time. */
export type Json =
  | null
  | boolean
  | number
  | string
  | Json[]
  | { [key: string]: Json };

/** Who made a revision, why, and when. Rust field names. */
export interface Meta {
  actor: string;
  reason: string | null;
  at: string;
}

/** The ten-field object of one revision. Rust snake_case field names. */
export interface PreimageInput {
  v: number;
  ledger: string;
  seq: number;
  block_height: number;
  table: string;
  document_id: string;
  version: number;
  op: "put" | "delete";
  meta: Meta;
  data: Json | null;
}

/** Proof that one revision is in the journal behind a digest (RFC 9162 2.1.3). */
export interface InclusionProof {
  leaf_index: number;
  tree_size: number;
  path: Uint8Array[];
}

/** Proof that a later journal still contains an earlier one (RFC 9162 2.1.4). */
export interface ConsistencyProof {
  old_size: number;
  new_size: number;
  path: Uint8Array[];
}
