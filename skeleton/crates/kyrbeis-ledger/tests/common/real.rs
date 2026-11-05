#![allow(dead_code)]
//! Conversions from plain test data to the real journal types.

use super::{LEDGER, PlainWrite, TABLES};
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, LedgerId, LedgerTip, RevisionMeta, TableName, Version, WriteOp,
};

/// Converts one plain write. Panics on ids the strategies never produce.
pub fn to_real(w: &PlainWrite) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new(&w.table).expect("test table name is valid"),
        document_id: DocumentId::new(&w.document_id).expect("test document id is valid"),
        expected_version: w.expected_version.map(Version),
        op: match &w.data {
            Some(data) => WriteOp::Put { data: data.clone() },
            None => WriteOp::Delete,
        },
        meta: RevisionMeta {
            actor: w.actor.clone(),
            reason: w.reason.clone(),
            at: w.at.clone(),
        },
    }
}

pub fn to_reals(block: &[PlainWrite]) -> Vec<DocumentWrite> {
    block.iter().map(to_real).collect()
}

/// A tip for ledger `LEDGER` with every table in `TABLES` created.
pub fn new_tip() -> LedgerTip {
    let mut tip = LedgerTip::new(LedgerId::new(LEDGER.to_string()));
    for t in TABLES {
        tip.create_table(TableName::new(t).expect("valid table"))
            .expect("fresh table");
    }
    tip
}
