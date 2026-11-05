// Application layer: ports, errors and command handlers. Declarations and re-exports only.
mod commands;
mod error;
mod memory;
mod ports;
mod proofs;
mod queries;

pub use commands::{
    CommitBlock, CreateLedger, CreateTable, IssueDigest, commit_block, create_ledger, create_table,
    issue_digest,
};
pub use error::AppError;
pub use memory::{MemoryClock, MemoryDigestStore, MemoryIds, MemoryJournalStore};
pub use ports::{Clock, DigestStore, IdGenerator, JournalStore};
pub use proofs::{prove_consistency, prove_inclusion};
pub use queries::{get_digest, get_document, get_history};
