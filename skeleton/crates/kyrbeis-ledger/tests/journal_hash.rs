// Examples for issue_digest (JRN-8.1, JRN-8.2). The Merkle mapping (JRN-8.3) is
// unreachable through the public API and is covered by a unit test in digest.rs.

use crate::common::{LEDGER, Model, PlainWrite, TABLES};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, JournalError, LedgerId, LedgerTip, RevisionMeta, RevisionSeq,
    TableName, Version, WriteOp,
};
use serde_json::json;

const AT: &str = "2026-11-01T12:00:00Z";

fn doc(i: u8) -> String {
    format!("01920000-0000-7000-8000-00000000000{i}")
}

fn plain(table: &str, i: u8, expected: Option<u64>, put: bool) -> PlainWrite {
    PlainWrite {
        table: table.to_string(),
        document_id: doc(i),
        expected_version: expected,
        data: if put { Some(json!({"n": i})) } else { None },
        actor: "tester".to_string(),
        reason: None,
        at: "2026-11-01T00:00:00Z".to_string(),
    }
}

fn real(w: &PlainWrite) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new(&w.table).unwrap(),
        document_id: DocumentId::new(&w.document_id).unwrap(),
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

fn fresh() -> (LedgerTip, Model) {
    let mut tip = LedgerTip::new(LedgerId::new(LEDGER.to_string()));
    for t in TABLES {
        tip.create_table(TableName::new(t).unwrap()).unwrap();
    }
    (tip, Model::with_tables(&TABLES))
}

fn commit(tip: &mut LedgerTip, model: &mut Model, block: Vec<PlainWrite>) {
    let writes: Vec<DocumentWrite> = block.iter().map(real).collect();
    tip.commit_block(&writes).unwrap();
    assert!(!model.apply(&block).is_empty());
}

#[test]
fn digest_fields_match_independent_model() {
    let (mut tip, mut model) = fresh();
    commit(
        &mut tip,
        &mut model,
        vec![
            plain("invoices", 0, None, true),
            plain("notes", 1, None, true),
        ],
    );
    commit(
        &mut tip,
        &mut model,
        vec![plain("invoices", 0, Some(0), true)],
    );
    commit(
        &mut tip,
        &mut model,
        vec![plain("notes", 1, Some(0), false)],
    );

    let d = tip.issue_digest(AT).unwrap();
    assert_eq!(d.tree_size, 4);
    assert_eq!(d.tip_seq, RevisionSeq(3));
    let expected = MerkleTree::from_leaves(model.leaves.clone())
        .root_at(4)
        .unwrap();
    assert_eq!(d.root, expected);
    assert_eq!(d.issued_at, AT);
}

#[test]
fn single_revision_digest_has_tip_seq_zero() {
    let (mut tip, mut model) = fresh();
    commit(&mut tip, &mut model, vec![plain("payments", 2, None, true)]);
    let d = tip.issue_digest(AT).unwrap();
    assert_eq!((d.tree_size, d.tip_seq), (1, RevisionSeq(0)));
    assert_eq!(
        d.root,
        MerkleTree::from_leaves(model.leaves.clone())
            .root_at(1)
            .unwrap()
    );
}

#[test]
fn empty_ledger_returns_empty_ledger() {
    let (tip, _) = fresh();
    assert_eq!(tip.issue_digest(AT), Err(JournalError::EmptyLedger));
}

#[test]
fn issue_digest_leaves_tip_unchanged() {
    let (mut tip, mut model) = fresh();
    commit(&mut tip, &mut model, vec![plain("invoices", 0, None, true)]);
    let (seq, height) = (tip.next_seq(), tip.next_height());
    let current = tip.current().clone();
    tip.issue_digest(AT).unwrap();
    tip.issue_digest("2026-11-02T00:00:00Z").unwrap();
    assert_eq!((tip.next_seq(), tip.next_height()), (seq, height));
    assert_eq!(tip.current(), &current);
    assert_eq!(
        tip.frontier(),
        &MerkleTree::from_leaves(model.leaves.clone()).frontier()
    );
}

#[test]
fn empty_ledger_issue_leaves_tip_unchanged() {
    let (tip, _) = fresh();
    let _ = tip.issue_digest(AT);
    assert_eq!(tip.next_seq(), 0);
    assert_eq!(tip.frontier(), &MerkleTree::new().frontier());
}
