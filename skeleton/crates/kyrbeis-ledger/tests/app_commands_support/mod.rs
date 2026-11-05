// Shared helpers for app_commands.rs; split out to keep each test file under 280 lines.
#![allow(dead_code, unused_imports)]

pub use kyrbeis_ledger::app::{
    AppError, CommitBlock, CreateLedger, CreateTable, IssueDigest, JournalStore, MemoryClock,
    MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table,
    issue_digest,
};
pub use kyrbeis_ledger::domain::journal::{
    BlockHeight, DigestId, DocumentId, DocumentWrite, JournalError, JournalEvent, LedgerId,
    LedgerTip, RevisionMeta, TableName, WriteOp,
};
pub use serde_json::json;

pub const DOC: &str = "00000000-0000-4000-8000-000000000001";

pub struct World {
    pub store: MemoryJournalStore,
    pub digests: MemoryDigestStore,
    pub clock: MemoryClock,
    pub ids: MemoryIds,
}

pub fn world() -> World {
    World {
        store: MemoryJournalStore::default(),
        digests: MemoryDigestStore::default(),
        clock: MemoryClock::default(),
        ids: MemoryIds::default(),
    }
}

pub fn put(table: &str) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new(table).expect("table"),
        document_id: DocumentId::new(DOC).expect("doc"),
        expected_version: None,
        op: WriteOp::Put {
            data: json!({ "n": 1 }),
        },
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    }
}

pub async fn ledger_with_table(w: &World) -> LedgerId {
    let id = create_ledger(
        &w.store,
        &w.ids,
        CreateLedger {
            name: "books".into(),
        },
    )
    .await
    .expect("ledger");
    create_table(
        &w.store,
        CreateTable {
            ledger: id.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("table");
    id
}

pub async fn commit(
    w: &World,
    ledger: &LedgerId,
    writes: Vec<DocumentWrite>,
) -> Result<BlockHeight, AppError> {
    commit_block(
        &w.store,
        CommitBlock {
            ledger: ledger.clone(),
            writes,
        },
    )
    .await
}
