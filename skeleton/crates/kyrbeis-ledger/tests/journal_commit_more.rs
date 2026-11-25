//! Failure and restore examples for LedgerTip (split from journal_commit.rs).
//! Expected leaf hashes come from the test-side `Model`, never from `LedgerTip`.
use crate::common::{LEDGER, Model, PlainWrite};
use kyrbeis_hash::HashError;
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, JournalError, LedgerId, LedgerTip, RevisionMeta, TableName, Version,
    WriteOp,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const DOC_A: &str = "01920000-0000-7000-8000-000000000001";
const DOC_B: &str = "01920000-0000-7000-8000-000000000002";
const AT: &str = "2026-11-01T00:00:00Z";

fn table(name: &str) -> TableName {
    TableName::new(name).expect("valid table name")
}

fn plain(t: &str, doc: &str, ev: Option<u64>, data: Option<Value>) -> PlainWrite {
    PlainWrite {
        table: t.to_string(),
        document_id: doc.to_string(),
        expected_version: ev,
        data,
        actor: "asha".to_string(),
        reason: Some("test".to_string()),
        at: AT.to_string(),
    }
}

fn real(w: &PlainWrite) -> DocumentWrite {
    DocumentWrite {
        table: table(&w.table),
        document_id: DocumentId::new(&w.document_id).expect("valid doc id"),
        expected_version: w.expected_version.map(Version),
        op: match &w.data {
            Some(d) => WriteOp::Put { data: d.clone() },
            None => WriteOp::Delete,
        },
        meta: RevisionMeta {
            actor: w.actor.clone(),
            reason: w.reason.clone(),
            at: w.at.clone(),
        },
    }
}

fn reals(block: &[PlainWrite]) -> Vec<DocumentWrite> {
    block.iter().map(real).collect()
}

fn new_tip() -> LedgerTip {
    let mut tip = LedgerTip::new(LedgerId::new(LEDGER.to_string()));
    for t in ["invoices", "payments"] {
        tip.create_table(table(t)).expect("create table");
    }
    tip
}

fn new_model() -> Model {
    Model::with_tables(&["invoices", "payments"])
}

fn assert_failure_changes_nothing(
    tip: &mut LedgerTip,
    model: &Model,
    block: &[PlainWrite],
    e: JournalError,
) {
    let (seq, height) = (tip.next_seq(), tip.next_height());
    let tables: BTreeSet<TableName> = tip.tables().clone();
    let current = tip.current().clone();
    assert_eq!(tip.commit_block(&reals(block)), Err(e));
    assert_eq!(tip.next_seq(), seq);
    assert_eq!(tip.next_height(), height);
    assert_eq!(tip.tables(), &tables);
    assert_eq!(tip.current(), &current);
    assert_eq!(
        tip.frontier(),
        &MerkleTree::from_leaves(model.leaves.clone()).frontier()
    );
}

// JRN-4.1, JRN-10.1, JRN-10.2, JRN-10.3
#[test]
fn failing_commits_leave_tip_unchanged() {
    let mut tip = new_tip();
    let mut model = new_model();
    let seed = vec![plain("invoices", DOC_A, None, Some(json!(1)))];
    model.apply(&seed);
    tip.commit_block(&reals(&seed)).expect("seed");
    let cases: Vec<(Vec<PlainWrite>, JournalError)> = vec![
        (vec![], JournalError::EmptyBlock),
        (
            vec![plain("ghost_table", DOC_B, None, Some(json!(1)))],
            JournalError::UnknownTable,
        ),
        (
            vec![
                plain("invoices", DOC_B, None, Some(json!(1))),
                plain("invoices", DOC_B, None, Some(json!(2))),
            ],
            JournalError::DuplicateDocumentInBlock,
        ),
    ];
    for (block, e) in cases {
        assert_failure_changes_nothing(&mut tip, &model, &block, e);
    }
}

// JRN-4.1: the second write fails after the first would have staged
#[test]
fn late_failure_discards_earlier_staged_writes() {
    let mut tip = new_tip();
    let mut model = new_model();
    let seed = vec![plain("invoices", DOC_A, None, Some(json!(1)))];
    model.apply(&seed);
    tip.commit_block(&reals(&seed)).expect("seed");
    let block = vec![
        plain("payments", DOC_B, None, Some(json!(1))),
        plain("invoices", DOC_A, Some(7), Some(json!(2))),
    ];
    assert_failure_changes_nothing(&mut tip, &model, &block, JournalError::VersionConflict);
}

// JRN-9.3, JRN-4.1: float data fails in hashing, after the version checks
#[test]
fn float_data_is_hash_error_and_changes_nothing() {
    let mut tip = new_tip();
    let model = new_model();
    let block = vec![
        plain("invoices", DOC_A, None, Some(json!(1))),
        plain("invoices", DOC_B, None, Some(json!({"f": 1.5}))),
    ];
    assert_failure_changes_nothing(
        &mut tip,
        &model,
        &block,
        JournalError::Hash(HashError::FloatNotAllowed),
    );
}

// JRN-10.5: per write, UnknownTable comes before later conflicts
#[test]
fn first_failing_write_in_order_is_reported() {
    let mut tip = new_tip();
    let block = vec![
        plain("invoices", DOC_A, Some(3), Some(json!(1))),
        plain("ghost_table", DOC_B, None, Some(json!(1))),
    ];
    assert_eq!(
        tip.commit_block(&reals(&block)),
        Err(JournalError::VersionConflict)
    );
}

// JRN-2.1, JRN-3.1, JRN-6.1: restore rebuilds exactly what commits built
#[test]
fn restore_equals_the_tip_built_by_commits() {
    let mut tip = new_tip();
    let mut records = Vec::new();
    let blocks = vec![
        vec![
            plain("invoices", DOC_A, None, Some(json!(1))),
            plain("payments", DOC_B, None, Some(json!(2))),
        ],
        vec![plain("invoices", DOC_A, Some(0), Some(json!(3)))],
        vec![plain("payments", DOC_B, Some(0), None)],
    ];
    for b in &blocks {
        records.extend(tip.commit_block(&reals(b)).expect("commit").revisions);
    }
    let tables: BTreeSet<TableName> = tip.tables().clone();
    let restored = LedgerTip::restore(
        LedgerId::new(LEDGER.to_string()),
        tables,
        records.iter().map(|r| r.leaf_hash),
        records.iter().map(|r| {
            (
                (r.table.clone(), r.document_id.clone()),
                (r.version, r.deleted),
            )
        }),
        tip.next_height(),
    );
    assert_eq!(restored, tip);
    assert_eq!(restored.next_seq(), 4);
    let key = (table("payments"), DocumentId::new(DOC_B).expect("doc"));
    assert_eq!(restored.current().get(&key), Some(&(Version(1), true)));
}

// JRN-2.1: restore of nothing equals new plus tables
#[test]
fn restore_with_no_revisions_is_empty_with_tables() {
    let tables: BTreeSet<TableName> = [table("invoices")].into_iter().collect();
    let tip = LedgerTip::restore(LedgerId::new("demo".to_string()), tables.clone(), [], [], 0);
    assert_eq!(tip.next_seq(), 0);
    assert_eq!(tip.tables(), &tables);
    assert_eq!(tip.frontier(), &MerkleTree::new().frontier());
}
