// Builders for equivalence.rs, split out to keep each test file under 280 lines.
#![allow(dead_code, unused_imports)]
use crate::common::{doc_id, fresh_ledger, put_new, table, test_pool};
pub use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentWrite, JournalEvent, LedgerId, Version, WriteOp,
};
pub use kyrbeis_ledger::{
    AppError, CommitBlock, CreateLedger, CreateTable, DigestStore, IdGenerator, IssueDigest,
    JournalStore, MemoryClock, MemoryDigestStore, MemoryJournalStore, commit_block, create_ledger,
    create_table, get_digest, get_document, get_history, issue_digest,
};
pub use kyrbeis_pg::__test_support::{decode_event, encode_event};
pub use kyrbeis_pg::{PgDigestStore, PgJournalStore};
pub use sqlx::{PgPool, Row};
pub use std::sync::atomic::{AtomicU64, Ordering};

/// Hands out the ledger id given at construction and unique digest ids.
pub struct Ids {
    ledger: LedgerId,
    digests: AtomicU64,
}

impl IdGenerator for Ids {
    fn ledger_id(&self) -> LedgerId {
        self.ledger.clone()
    }
    fn digest_id(&self) -> DigestId {
        let n = self.digests.fetch_add(1, Ordering::SeqCst) + 1;
        DigestId::new(format!("{}-d{n}", self.ledger.as_str()))
    }
}

pub fn ids(ledger: &LedgerId) -> Ids {
    Ids {
        ledger: ledger.clone(),
        digests: AtomicU64::new(0),
    }
}

pub fn update(table_name: &str, n: u64, version: u64) -> DocumentWrite {
    DocumentWrite {
        expected_version: Some(Version(version)),
        ..put_new(table_name, n)
    }
}

pub fn delete(table_name: &str, n: u64, version: u64) -> DocumentWrite {
    DocumentWrite {
        op: WriteOp::Delete,
        ..update(table_name, n, version)
    }
}

pub fn block(ledger: &LedgerId, writes: Vec<DocumentWrite>) -> CommitBlock {
    CommitBlock {
        ledger: ledger.clone(),
        writes,
    }
}

pub fn tables(ledger: &LedgerId, name: &str) -> CreateTable {
    CreateTable {
        ledger: ledger.clone(),
        name: name.to_string(),
    }
}

/// Appends one block, then the same block again: the second is at a stale position.
pub async fn stale_append<S: JournalStore>(store: &S, ledger: &LedgerId) -> Result<(), AppError> {
    let mut tip = store.load_tip(ledger).await?;
    let block = tip.commit_block(&[put_new("invoices", 7)])?;
    store.append_block(ledger, &block, &block.events).await?;
    store.append_block(ledger, &block, &block.events).await
}
