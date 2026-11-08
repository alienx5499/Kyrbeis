//! Revision rows built from real canonical bytes, for the revision-check tests.
use kyrbeis_hash::{Meta, Op, PreimageInput, canonical_preimage, leaf_hash};
use kyrbeis_ledger::domain::journal::{
    DocumentId, RevisionRecord, RevisionSeq, TableName, Version,
};
use kyrbeis_verification::domain::TamperFinding as F;

pub const DOC: &str = "00000000-0000-4000-8000-000000000001";

pub fn bytes_for(seq: u64, table: &str, doc: &str, version: u64) -> Vec<u8> {
    canonical_preimage(&PreimageInput {
        v: 1,
        ledger: "l".to_string(),
        seq,
        block_height: 0,
        table: table.to_string(),
        document_id: doc.to_string(),
        version,
        op: Op::Delete,
        meta: Meta {
            actor: "a".to_string(),
            reason: None,
            at: "2026-01-01T00:00:00Z".to_string(),
        },
        data: None,
    })
    .unwrap()
}

/// A row whose columns, bytes and leaf all agree.
pub fn row(seq: u64) -> RevisionRecord {
    let canonical_bytes = bytes_for(seq, "t", DOC, seq);
    RevisionRecord {
        seq: RevisionSeq(seq),
        table: TableName::new("t").unwrap(),
        document_id: DocumentId::new(DOC).unwrap(),
        version: Version(seq),
        leaf_hash: leaf_hash(&canonical_bytes),
        canonical_bytes,
        deleted: true,
    }
}

pub fn rows(n: u64) -> Vec<RevisionRecord> {
    (0..n).map(row).collect()
}

pub fn is_altered(f: &F, want: u64) -> bool {
    matches!(f, F::RevisionAltered { seq, .. } if seq.0 == want)
}
