//! Property 10: history and current document match the commits (JRN-15.1, JRN-15.2).

use crate::common::{Model, ModelRevision, TABLES, arb_block, to_reals};
use kyrbeis_ledger::app::{
    CommitBlock, CreateLedger, CreateTable, IdGenerator, MemoryJournalStore, commit_block,
    create_ledger, create_table, get_document, get_history,
};
use kyrbeis_ledger::domain::journal::{DigestId, DocumentId, LedgerId, RevisionRecord, TableName};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/app_history_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// Draws a block for the model's current state, deterministically from `seed`.
fn draw_block(model: &Model, seed: u64) -> Vec<crate::common::PlainWrite> {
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

/// Names the ledger like the model does, so preimages (which hold the ledger id) match.
struct ModelIds;

impl IdGenerator for ModelIds {
    fn ledger_id(&self) -> LedgerId {
        LedgerId::new(crate::common::LEDGER.to_string())
    }
    fn digest_id(&self) -> DigestId {
        DigestId::new("unused".to_string())
    }
}

/// A document id the strategies never produce, so it is always unknown.
const UNKNOWN_DOC: &str = "01920000-0000-7000-8000-0000000000ff";

fn same(rec: &RevisionRecord, m: &ModelRevision) -> bool {
    rec.seq.0 == m.seq
        && rec.table.as_str() == m.table
        && rec.document_id.as_str() == m.document_id
        && rec.version.0 == m.version
        && rec.canonical_bytes == m.canonical_bytes
        && rec.leaf_hash == m.leaf_hash
        && rec.deleted == m.deleted
}

/// Compares every known document, plus an unknown one, with the model.
async fn check_all(
    store: &MemoryJournalStore,
    ledger: &LedgerId,
    model: &Model,
) -> Result<(), TestCaseError> {
    for table in TABLES {
        let t = TableName::new(table).expect("table");
        for i in 0u8..4 {
            let id = format!("01920000-0000-7000-8000-00000000000{i}");
            let d = DocumentId::new(&id).expect("doc");
            let key = (table.to_string(), id);
            let expected: &[ModelRevision] =
                model.history.get(&key).map(|v| v.as_slice()).unwrap_or(&[]);
            // proves JRN-15.1: history equals the model's list, in version order
            let history = get_history(store, ledger, &t, &d).await.expect("history");
            prop_assert_eq!(history.len(), expected.len());
            for (rec, m) in history.iter().zip(expected) {
                prop_assert!(same(rec, m), "record {:?} differs from model {:?}", rec, m);
            }
            for (n, rec) in history.iter().enumerate() {
                prop_assert_eq!(rec.version.0, n as u64);
            }
            // proves JRN-15.2: the document is the last record, or None if deleted or unknown
            let current = get_document(store, ledger, &t, &d).await.expect("get");
            match expected.last() {
                Some(last) if !last.deleted => {
                    prop_assert!(current.as_ref().is_some_and(|r| same(r, last)));
                }
                _ => prop_assert_eq!(current, None),
            }
        }
        let d = DocumentId::new(UNKNOWN_DOC).expect("doc");
        let history = get_history(store, ledger, &t, &d).await.expect("history");
        prop_assert!(history.is_empty());
        let current = get_document(store, ledger, &t, &d).await.expect("get");
        prop_assert_eq!(current, None);
    }
    Ok(())
}

async fn run(seeds: Vec<u64>) -> Result<(), TestCaseError> {
    let store = MemoryJournalStore::default();
    let ledger = create_ledger(
        &store,
        &ModelIds,
        CreateLedger {
            name: "books".into(),
        },
    )
    .await
    .expect("ledger");
    for t in TABLES {
        create_table(
            &store,
            CreateTable {
                ledger: ledger.clone(),
                name: t.into(),
            },
        )
        .await
        .expect("table");
    }
    let mut model = Model::with_tables(&TABLES);
    for seed in seeds {
        let block = draw_block(&model, seed);
        let expected = model.expected_error(&block);
        let result = commit_block(
            &store,
            CommitBlock {
                ledger: ledger.clone(),
                writes: to_reals(&block),
            },
        )
        .await;
        match result {
            Ok(_) => {
                prop_assert!(expected.is_none());
                model.apply(&block);
            }
            // a rejected block leaves history unchanged: the check below uses the old model
            Err(_) => prop_assert!(expected.is_some()),
        }
        check_all(&store, &ledger, &model).await?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 10: History and current document match the commits
    // proves JRN-15.1, JRN-15.2
    #[test]
    fn history_and_current_document_match_the_commits(
        seeds in prop::collection::vec(any::<u64>(), 1..15),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(run(seeds))?;
    }
}
