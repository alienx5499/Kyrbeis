#![allow(dead_code)]
//! Test helpers for the journal spec. Plain data only: the domain types
//! (LedgerTip, DocumentWrite, ...) do not exist yet, and `Model` never calls them.
//! Later tasks extend this file with conversions to the real types.

use kyrbeis_hash::{Meta, Op, PreimageInput, canonical_preimage, leaf_hash};
use serde_json::Value;
use std::collections::BTreeMap;

mod real;
mod strategies;
#[allow(unused_imports)]
pub use real::{new_tip, to_real, to_reals};
#[allow(unused_imports)]
pub use strategies::*;
pub const LEDGER: &str = "demo";
pub const TABLES: [&str; 3] = ["invoices", "payments", "notes"];

/// Table name that is not in `TABLES` (never created in the model).
pub const UNKNOWN_TABLE: &str = "ghost_table";

/// A write as plain data. `data: None` means Delete.
#[derive(Debug, Clone, PartialEq)]
pub struct PlainWrite {
    pub table: String,
    pub document_id: String,
    pub expected_version: Option<u64>,
    pub data: Option<Value>,
    pub actor: String,
    pub reason: Option<String>,
    pub at: String,
}

/// The first failing check, as the model reports it (mirrors JRN-10.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    EmptyBlock,
    DuplicateDocumentInBlock,
    UnknownTable,
    WriteAfterDelete,
    DeleteMissing,
    VersionConflict,
    FloatData,
}

/// One revision the model expects to be committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRevision {
    pub seq: u64,
    pub block_height: u64,
    pub table: String,
    pub document_id: String,
    pub version: u64,
    pub deleted: bool,
    pub canonical_bytes: Vec<u8>,
    pub leaf_hash: [u8; 32],
}

/// Test-side picture of a ledger. Never touches `LedgerTip`.
#[derive(Debug, Clone, Default)]
pub struct Model {
    pub tables: Vec<String>,
    pub leaves: Vec<[u8; 32]>,
    /// (table, document_id) -> (version, deleted)
    pub current: BTreeMap<(String, String), (u64, bool)>,
    pub history: BTreeMap<(String, String), Vec<ModelRevision>>,
    pub next_seq: u64,
    pub next_height: u64,
}

impl Model {
    pub fn with_tables(tables: &[&str]) -> Self {
        Model {
            tables: tables.iter().map(|t| t.to_string()).collect(),
            ..Model::default()
        }
    }

    /// Walks the checks in JRN-10.5 order and returns the first failure.
    pub fn expected_error(&self, block: &[PlainWrite]) -> Option<ModelError> {
        if block.is_empty() {
            return Some(ModelError::EmptyBlock);
        }
        let mut seen = std::collections::BTreeSet::new();
        for w in block {
            if !seen.insert((&w.table, &w.document_id)) {
                return Some(ModelError::DuplicateDocumentInBlock);
            }
        }
        for w in block {
            if !self.tables.contains(&w.table) {
                return Some(ModelError::UnknownTable);
            }
            let state = self.current.get(&(w.table.clone(), w.document_id.clone()));
            if matches!(state, Some((_, true))) {
                return Some(ModelError::WriteAfterDelete);
            }
            if w.data.is_none() && state.is_none() {
                return Some(ModelError::DeleteMissing);
            }
            let ok = match (state, w.expected_version) {
                (None, None) => true,
                (Some((v, false)), Some(e)) => *v == e,
                _ => false,
            };
            if !ok {
                return Some(ModelError::VersionConflict);
            }
            if w.data.as_ref().is_some_and(has_float) {
                return Some(ModelError::FloatData);
            }
        }
        None
    }

    /// Applies a block that passes `expected_error`; returns the revisions it adds.
    /// Returns an empty vector (and changes nothing) when the block would fail.
    pub fn apply(&mut self, block: &[PlainWrite]) -> Vec<ModelRevision> {
        if self.expected_error(block).is_some() {
            return Vec::new();
        }
        let height = self.next_height;
        let mut added = Vec::new();
        for w in block {
            let key = (w.table.clone(), w.document_id.clone());
            let version = self.current.get(&key).map_or(0, |(v, _)| v + 1);
            let bytes = canonical_preimage(&self.preimage(w, self.next_seq, height, version))
                .expect("model block already validated");
            let rev = ModelRevision {
                seq: self.next_seq,
                block_height: height,
                table: w.table.clone(),
                document_id: w.document_id.clone(),
                version,
                deleted: w.data.is_none(),
                leaf_hash: leaf_hash(&bytes),
                canonical_bytes: bytes,
            };
            self.leaves.push(rev.leaf_hash);
            self.current.insert(key.clone(), (version, rev.deleted));
            self.history.entry(key).or_default().push(rev.clone());
            self.next_seq += 1;
            added.push(rev);
        }
        self.next_height += 1;
        added
    }

    /// The model's own preimage builder (JRN-9.1).
    pub fn preimage(&self, w: &PlainWrite, seq: u64, height: u64, version: u64) -> PreimageInput {
        PreimageInput {
            v: 1,
            ledger: LEDGER.to_string(),
            seq,
            block_height: height,
            table: w.table.clone(),
            document_id: w.document_id.clone(),
            version,
            op: if w.data.is_some() {
                Op::Put
            } else {
                Op::Delete
            },
            meta: Meta {
                actor: w.actor.clone(),
                reason: w.reason.clone(),
                at: w.at.clone(),
            },
            data: w.data.clone(),
        }
    }
}

pub fn has_float(v: &Value) -> bool {
    match v {
        Value::Number(n) => n.is_f64(),
        Value::Array(a) => a.iter().any(has_float),
        Value::Object(o) => o.values().any(has_float),
        _ => false,
    }
}
