// Shared helpers for app_writes_props.rs; split out to keep each test file under 280 lines.
#![allow(dead_code, unused_imports)]

pub use crate::common::{Model, PlainWrite, TABLES, arb_block, to_reals};
pub use kyrbeis_ledger::app::{
    CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock, MemoryDigestStore, MemoryIds,
    MemoryJournalStore, commit_block, create_ledger, create_table, get_digest, get_document,
    get_history, issue_digest, prove_consistency, prove_inclusion,
};
pub use kyrbeis_ledger::domain::journal::{DigestId, DocumentId, LedgerId, TableName};
pub use proptest::prelude::*;
pub use proptest::strategy::ValueTree;
pub use proptest::test_runner::{
    Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner,
};

pub fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/app_writes_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step. Seeds pick blocks, documents and digests from the current state.
#[derive(Debug, Clone)]
pub enum Step {
    CreateTable(usize),
    Commit(u64),
    CommitEmpty,
    CommitUnknownLedger(u64),
    CreateTableUnknownLedger,
    IssueDigest,
    IssueDigestUnknownLedger,
    GetDocument(u64),
    GetHistory(u64),
    GetDigest(usize),
    ProveInclusion(u64, usize),
    ProveConsistency(usize, usize),
}

pub fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        2 => (0..TABLES.len()).prop_map(Step::CreateTable),
        5 => any::<u64>().prop_map(Step::Commit),
        1 => Just(Step::CommitEmpty),
        1 => any::<u64>().prop_map(Step::CommitUnknownLedger),
        1 => Just(Step::CreateTableUnknownLedger),
        3 => Just(Step::IssueDigest),
        1 => Just(Step::IssueDigestUnknownLedger),
        2 => any::<u64>().prop_map(Step::GetDocument),
        2 => any::<u64>().prop_map(Step::GetHistory),
        2 => (0usize..8).prop_map(Step::GetDigest),
        2 => (any::<u64>(), 0usize..8).prop_map(|(s, d)| Step::ProveInclusion(s % 12, d)),
        2 => (0usize..8, 0usize..8).prop_map(|(a, b)| Step::ProveConsistency(a, b)),
    ]
}

/// Draws a block for the model's current state, deterministically from `seed`.
pub fn draw_block(model: &Model, seed: u64) -> Vec<PlainWrite> {
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_mut(8) {
        chunk.copy_from_slice(&seed.to_le_bytes());
    }
    let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &bytes);
    let mut runner = TestRunner::new_with_rng(Config::default(), rng);
    arb_block(model)
        .new_tree(&mut runner)
        .expect("strategy never rejects")
        .current()
}

/// Picks the table and document a query should ask about, from a seeded block.
pub fn pick_doc(model: &Model, seed: u64) -> (TableName, DocumentId) {
    let block = draw_block(model, seed);
    // the strategy may yield an empty block (the empty-block case); ask about a fixed document then
    let (table, doc) = block.first().map_or(
        (
            TABLES[0].to_string(),
            "00000000-0000-4000-8000-000000000001".to_string(),
        ),
        |w| (w.table.clone(), w.document_id.clone()),
    );
    (
        TableName::new(&table).expect("table"),
        DocumentId::new(&doc).expect("doc"),
    )
}

pub struct World {
    pub store: MemoryJournalStore,
    pub digests: MemoryDigestStore,
    pub clock: MemoryClock,
    pub ids: MemoryIds,
}

impl World {
    pub fn total(&self) -> u64 {
        self.store.writes() + self.digests.writes()
    }
}

/// An issued digest id, or an unknown one when none exists at that index.
pub fn pick(issued: &[DigestId], i: usize) -> DigestId {
    if issued.is_empty() || i > issued.len() {
        DigestId::new("missing".into())
    } else {
        issued[i % issued.len()].clone()
    }
}
