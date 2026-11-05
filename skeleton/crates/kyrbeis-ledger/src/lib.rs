// Crate root: module declaration and crate-root re-exports only.
pub mod app;
pub mod domain;

pub use app::{
    AppError, Clock, CommitBlock, CreateLedger, CreateTable, DigestStore, IdGenerator, IssueDigest,
    JournalStore, MemoryClock, MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block,
    create_ledger, create_table, get_digest, get_document, get_history, issue_digest,
    prove_consistency, prove_inclusion,
};
pub use domain::merkle::{
    ConsistencyProof, Frontier, Hash, InclusionProof, MerkleError, MerkleTree, verify_consistency,
    verify_inclusion,
};
