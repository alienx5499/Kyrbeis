//! `get_history` reads one document's rows, not the whole journal (S4.1, S4.3).

use kyrbeis_ledger::app::{
    CommitBlock, CreateLedger, CreateTable, MemoryIds, MemoryJournalStore, commit_block,
    create_ledger, create_table, get_history,
};
use kyrbeis_ledger::domain::journal::{
    CommittedBlock, DocumentId, DocumentWrite, JournalEvent, LedgerId, LedgerTip, RevisionMeta,
    RevisionRecord, RevisionSeq, TableName, Version, WriteOp,
};
use kyrbeis_ledger::{AppError, JournalStore};
use proptest::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

/// A store that counts every revision row it hands out, and every call to
/// `document_revisions`.
#[derive(Default)]
struct CountingStore {
    inner: MemoryJournalStore,
    rows_read: AtomicU64,
    document_calls: AtomicU64,
}

impl CountingStore {
    fn count(&self, n: usize) {
        self.rows_read
            .fetch_add(u64::try_from(n).unwrap_or(u64::MAX), Ordering::SeqCst);
    }
}

impl JournalStore for CountingStore {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        self.inner.create_ledger(id).await
    }
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        self.inner.load_tip(id).await
    }
    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.create_table(id, table, events).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.append_block(id, block, events).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let rows = self.inner.revisions(id, range).await?;
        self.count(rows.len());
        Ok(rows)
    }
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        let (rows, bad) = self.inner.revisions_lenient(id, range).await?;
        self.count(rows.len());
        Ok((rows, bad))
    }
    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.document_calls.fetch_add(1, Ordering::SeqCst);
        let rows = self.inner.document_revisions(ledger, table, doc).await?;
        self.count(rows.len());
        Ok(rows)
    }
}

const TABLES: [&str; 2] = ["invoices", "notes"];

fn doc(n: u64) -> DocumentId {
    DocumentId::new(&format!("00000000-0000-4000-8000-{n:012}")).expect("doc")
}

fn put(table: &str, n: u64, expected: Option<u64>) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new(table).expect("table"),
        document_id: doc(n),
        expected_version: expected.map(Version),
        op: WriteOp::Put {
            data: json!({ "n": n }),
        },
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    }
}

async fn ledger_with_tables<S: JournalStore>(store: &S) -> LedgerId {
    let ledger = create_ledger(
        store,
        &MemoryIds::default(),
        CreateLedger {
            name: "books".into(),
        },
    )
    .await
    .expect("ledger");
    for t in TABLES {
        create_table(
            store,
            CreateTable {
                ledger: ledger.clone(),
                name: t.into(),
            },
        )
        .await
        .expect("table");
    }
    ledger
}

/// One write per block; returns how many revisions each (table, doc) holds.
async fn commit_ops<S: JournalStore>(
    store: &S,
    ledger: &LedgerId,
    ops: &[(usize, u64)],
) -> BTreeMap<(usize, u64), u64> {
    let mut versions: BTreeMap<(usize, u64), u64> = BTreeMap::new();
    for &(t, n) in ops {
        let expected = versions.get(&(t, n)).map(|v| v - 1);
        commit_block(
            store,
            CommitBlock {
                ledger: ledger.clone(),
                writes: vec![put(TABLES[t], n, expected)],
            },
        )
        .await
        .expect("commit");
        *versions.entry((t, n)).or_insert(0) += 1;
    }
    versions
}

// proves S4.3: history reads only the document's rows, through document_revisions.
#[tokio::test]
async fn get_history_reads_only_the_document() {
    let store = CountingStore::default();
    let ledger = ledger_with_tables(&store).await;
    let ops = [
        (0, 1),
        (0, 2),
        (0, 1),
        (1, 1),
        (0, 3),
        (0, 1),
        (0, 2),
        (1, 2),
    ];
    let versions = commit_ops(&store, &ledger, &ops).await;
    let wanted = versions[&(0, 1)];
    assert_eq!(wanted, 3);
    assert!(ops.len() as u64 > wanted);

    let table = TableName::new(TABLES[0]).expect("table");
    let history = get_history(&store, &ledger, &table, &doc(1))
        .await
        .expect("history");

    assert_eq!(history.len() as u64, wanted);
    assert_eq!(store.document_calls.load(Ordering::SeqCst), 1);
    assert_eq!(store.rows_read.load(Ordering::SeqCst), wanted);
}

// proves S4: the memory store's document_revisions equals a full scan filtered by document.
proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn memory_document_revisions_matches_full_scan(
        ops in prop::collection::vec((0usize..2, 0u64..4), 0..20),
        probe in (0usize..2, 0u64..5),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let store = MemoryJournalStore::default();
            let ledger = ledger_with_tables(&store).await;
            commit_ops(&store, &ledger, &ops).await;
            let table = TableName::new(TABLES[probe.0]).expect("table");
            let id = doc(probe.1);
            let scan: Vec<RevisionRecord> = store
                .revisions(&ledger, 0..u64::MAX)
                .await
                .expect("scan")
                .into_iter()
                .filter(|r| r.table == table && r.document_id == id)
                .collect();
            let direct = store
                .document_revisions(&ledger, &table, &id)
                .await
                .expect("direct");
            prop_assert_eq!(direct, scan);
            Ok(())
        })?;
    }
}
