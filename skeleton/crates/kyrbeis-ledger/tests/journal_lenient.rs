//! `JournalStore::revisions_lenient` on the memory store: typed records never fail to decode.
//! proves T14.1
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, WriteOp,
};
use kyrbeis_ledger::{
    CommitBlock, CreateLedger, CreateTable, JournalStore, MemoryIds, MemoryJournalStore,
    commit_block, create_ledger, create_table,
};

#[tokio::test]
async fn memory_store_lenient_read_has_no_undecodable_rows() {
    let (store, ids) = (MemoryJournalStore::default(), MemoryIds::default());
    let ledger = create_ledger(&store, &ids, CreateLedger { name: "l".into() })
        .await
        .expect("ledger");
    let table = CreateTable {
        ledger: ledger.clone(),
        name: "t".into(),
    };
    create_table(&store, table).await.expect("table");
    let write = DocumentWrite {
        table: TableName::new("t").expect("table"),
        document_id: DocumentId::new("00000000-0000-4000-8000-000000000001").expect("doc"),
        expected_version: None,
        op: WriteOp::Put {
            data: serde_json::json!({ "n": 1 }),
        },
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    };
    let block = CommitBlock {
        ledger: ledger.clone(),
        writes: vec![write],
    };
    commit_block(&store, block).await.expect("block");
    let (records, undecodable) = store
        .revisions_lenient(&ledger, 0..u64::MAX)
        .await
        .expect("read");
    assert_eq!(records.len(), 1);
    assert!(undecodable.is_empty());
}
