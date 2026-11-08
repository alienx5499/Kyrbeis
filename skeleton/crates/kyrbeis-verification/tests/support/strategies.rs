//! Proptest strategies: blocks of writes over two tables and four documents.
//! The shape follows `arb_write` in the `kyrbeis-pg` tests.
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, Version, WriteOp,
};
use proptest::prelude::*;

pub const DOCS: [&str; 4] = [
    "00000000-0000-4000-8000-000000000001",
    "00000000-0000-4000-8000-000000000002",
    "00000000-0000-4000-8000-000000000003",
    "00000000-0000-4000-8000-000000000004",
];
pub const TABLES: [&str; 2] = ["alpha", "beta"];

/// One block of writes and how many digests are issued right after it.
#[derive(Debug, Clone)]
pub struct Step {
    pub writes: Vec<DocumentWrite>,
    pub digests_after: u8,
}

fn arb_meta() -> impl Strategy<Value = RevisionMeta> {
    (
        prop::sample::select(vec!["alice", "bob"]),
        prop::option::of(prop::sample::select(vec!["fix", "audit"])),
        prop::sample::select(vec!["2026-01-01T00:00:00Z", "2026-03-15T10:30:00Z"]),
    )
        .prop_map(|(actor, reason, at)| RevisionMeta {
            actor: actor.to_string(),
            reason: reason.map(str::to_string),
            at: at.to_string(),
        })
}

/// One put or delete against two tables and four documents. Expected versions
/// are sometimes wrong, so some blocks are rejected and never reach the journal.
pub fn arb_write() -> impl Strategy<Value = DocumentWrite> {
    (
        prop::sample::select(TABLES.to_vec()),
        0u64..4,
        prop::option::of(0u64..4),
        prop::option::weighted(
            0.8,
            (0u64..1000).prop_map(|n| serde_json::json!({ "n": n })),
        ),
        arb_meta(),
    )
        .prop_map(|(t, doc, expected, data, meta)| DocumentWrite {
            table: TableName::new(t).expect("table"),
            document_id: DocumentId::new(DOCS[doc as usize]).expect("doc"),
            expected_version: expected.map(Version),
            op: match data {
                Some(data) => WriteOp::Put { data },
                None => WriteOp::Delete,
            },
            meta,
        })
}

/// 1 to 4 writes, then 0 to 2 digests.
pub fn arb_step() -> impl Strategy<Value = Step> {
    (prop::collection::vec(arb_write(), 1..=4), 0u8..=2).prop_map(|(writes, digests_after)| Step {
        writes,
        digests_after,
    })
}

/// 1 to 12 steps.
pub fn arb_steps() -> impl Strategy<Value = Vec<Step>> {
    prop::collection::vec(arb_step(), 1..=12)
}
