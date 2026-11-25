//! Examples for LedgerTip::new, restore, create_table and commit_block.
//! Expected leaf hashes come from the test-side `Model`, never from `LedgerTip`.
use crate::common::{LEDGER, Model, PlainWrite};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{
    BlockHeight, DocumentId, DocumentWrite, JournalError, JournalEvent, LedgerId, LedgerTip,
    RevisionMeta, RevisionSeq, TableName, Version, WriteOp,
};
use serde_json::{Value, json};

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

/// Asserts the tip equals the model's picture of the journal.
fn assert_matches_model(tip: &LedgerTip, model: &Model) {
    assert_eq!(tip.next_seq(), model.next_seq);
    assert_eq!(tip.next_height(), model.next_height);
    assert_eq!(
        tip.frontier(),
        &MerkleTree::from_leaves(model.leaves.clone()).frontier()
    );
    for ((t, d), (v, del)) in &model.current {
        let key = (table(t), DocumentId::new(d).expect("doc"));
        assert_eq!(tip.current().get(&key), Some(&(Version(*v), *del)));
    }
    assert_eq!(tip.current().len(), model.current.len());
}

// JRN-2.1, JRN-3.1
#[test]
fn new_tip_is_empty() {
    let tip = LedgerTip::new(LedgerId::new("demo".to_string()));
    assert_eq!(tip.id().as_str(), "demo");
    assert_eq!(tip.next_seq(), 0);
    assert_eq!(tip.next_height(), 0);
    assert_eq!(tip.frontier(), &MerkleTree::new().frontier());
    assert!(tip.tables().is_empty());
    assert!(tip.current().is_empty());
}

// JRN-11.1
#[test]
fn create_table_returns_table_created_and_records_it() {
    let mut tip = LedgerTip::new(LedgerId::new("demo".to_string()));
    let ev = tip.create_table(table("invoices"));
    assert_eq!(
        ev,
        Ok(JournalEvent::TableCreated {
            table: table("invoices")
        })
    );
    assert!(tip.tables().contains(&table("invoices")));
}

// JRN-10.4
#[test]
fn create_table_twice_is_table_exists_and_changes_nothing() {
    let mut tip = new_tip();
    let tables_before = tip.tables().clone();
    assert_eq!(
        tip.create_table(table("invoices")),
        Err(JournalError::TableExists)
    );
    assert_eq!(tip.tables(), &tables_before);
    assert_eq!(tip.next_seq(), 0);
}

// JRN-4.2, JRN-5.1, JRN-6.1, JRN-9.1, JRN-9.2, JRN-2.1, JRN-3.1
#[test]
fn first_put_gets_seq_zero_height_zero_version_zero_and_model_leaf() {
    let mut tip = new_tip();
    let mut model = new_model();
    let block = vec![plain("invoices", DOC_A, None, Some(json!({"total": 100})))];
    let expected = model.apply(&block);
    let committed = tip.commit_block(&reals(&block)).expect("commit");
    assert_eq!(committed.height, BlockHeight(0));
    assert_eq!(committed.first_seq, RevisionSeq(0));
    assert_eq!(committed.last_seq, RevisionSeq(0));
    let r = &committed.revisions[0];
    assert_eq!(r.version, Version(0));
    assert!(!r.deleted);
    assert_eq!(r.canonical_bytes, expected[0].canonical_bytes);
    assert_eq!(r.leaf_hash, expected[0].leaf_hash);
    assert_matches_model(&tip, &model);
}

// JRN-9.1: ledger id, height, seq and meta are all inside the hashed bytes.
#[test]
fn leaf_changes_with_ledger_id() {
    let block = vec![plain("invoices", DOC_A, None, Some(json!({"n": 1})))];
    let mut a = new_tip();
    let mut b = LedgerTip::new(LedgerId::new("other".to_string()));
    b.create_table(table("invoices")).expect("table");
    let ha = a.commit_block(&reals(&block)).expect("a").revisions[0].leaf_hash;
    let hb = b.commit_block(&reals(&block)).expect("b").revisions[0].leaf_hash;
    assert_ne!(ha, hb);
}

// JRN-4.2, JRN-5.1, JRN-11.2: several writes keep write order and seqs
#[test]
fn multi_write_block_keeps_write_order() {
    let mut tip = new_tip();
    let mut model = new_model();
    let block = vec![
        plain("payments", DOC_B, None, Some(json!("x"))),
        plain("invoices", DOC_A, None, Some(json!([1, 2]))),
    ];
    let expected = model.apply(&block);
    let c = tip.commit_block(&reals(&block)).expect("commit");
    assert_eq!((c.first_seq, c.last_seq), (RevisionSeq(0), RevisionSeq(1)));
    for (i, r) in c.revisions.iter().enumerate() {
        assert_eq!(r.seq, RevisionSeq(i as u64));
        assert_eq!(r.leaf_hash, expected[i].leaf_hash);
        assert_eq!(r.table.as_str(), expected[i].table);
        assert_eq!(r.document_id.as_str(), expected[i].document_id);
    }
    assert_eq!(c.events.len(), 3);
    assert_eq!(
        c.events[0],
        JournalEvent::BlockCommitted {
            height: BlockHeight(0),
            first_seq: RevisionSeq(0),
            last_seq: RevisionSeq(1)
        }
    );
    for (i, r) in c.revisions.iter().enumerate() {
        assert_eq!(
            c.events[i + 1],
            JournalEvent::RevisionAppended {
                seq: r.seq,
                table: r.table.clone(),
                document_id: r.document_id.clone(),
                version: r.version,
                leaf_hash: r.leaf_hash,
            }
        );
    }
    assert_matches_model(&tip, &model);
}

// JRN-6.2, JRN-3.1
#[test]
fn second_put_is_version_one_in_height_one() {
    let mut tip = new_tip();
    let mut model = new_model();
    let b1 = vec![plain("invoices", DOC_A, None, Some(json!({"v": 1})))];
    let b2 = vec![plain("invoices", DOC_A, Some(0), Some(json!({"v": 2})))];
    model.apply(&b1);
    let exp = model.apply(&b2);
    tip.commit_block(&reals(&b1)).expect("b1");
    let c = tip.commit_block(&reals(&b2)).expect("b2");
    assert_eq!(c.height, BlockHeight(1));
    assert_eq!(c.first_seq, RevisionSeq(1));
    assert_eq!(c.revisions[0].version, Version(1));
    assert_eq!(c.revisions[0].leaf_hash, exp[0].leaf_hash);
    assert_matches_model(&tip, &model);
}

// JRN-6.3
#[test]
fn version_conflicts() {
    let mut tip = new_tip();
    let b1 = vec![plain("invoices", DOC_A, None, Some(json!(1)))];
    tip.commit_block(&reals(&b1)).expect("b1");
    for ev in [None, Some(1), Some(5)] {
        let w = vec![plain("invoices", DOC_A, ev, Some(json!(2)))];
        assert_eq!(
            tip.commit_block(&reals(&w)),
            Err(JournalError::VersionConflict)
        );
    }
    // A new document with Some(_) is a conflict too.
    let w = vec![plain("invoices", DOC_B, Some(0), Some(json!(2)))];
    assert_eq!(
        tip.commit_block(&reals(&w)),
        Err(JournalError::VersionConflict)
    );
}

// JRN-7.1, JRN-5.1, JRN-9.2
#[test]
fn delete_adds_version_plus_one_revision_marked_deleted() {
    let mut tip = new_tip();
    let mut model = new_model();
    let b1 = vec![plain("invoices", DOC_A, None, Some(json!({"a": 1})))];
    let b2 = vec![plain("invoices", DOC_A, Some(0), None)];
    model.apply(&b1);
    let exp = model.apply(&b2);
    tip.commit_block(&reals(&b1)).expect("b1");
    let c = tip.commit_block(&reals(&b2)).expect("delete");
    let r = &c.revisions[0];
    assert_eq!(r.version, Version(1));
    assert!(r.deleted);
    assert_eq!(r.canonical_bytes, exp[0].canonical_bytes);
    assert_eq!(r.leaf_hash, exp[0].leaf_hash);
    let key = (table("invoices"), DocumentId::new(DOC_A).expect("doc"));
    assert_eq!(tip.current().get(&key), Some(&(Version(1), true)));
    assert_matches_model(&tip, &model);
}

// JRN-7.2, JRN-7.3, JRN-7.4
#[test]
fn delete_rules_take_precedence_over_version_conflict() {
    let mut tip = new_tip();
    let missing = vec![plain("invoices", DOC_A, Some(9), None)];
    assert_eq!(
        tip.commit_block(&reals(&missing)),
        Err(JournalError::DeleteMissing)
    );
    tip.commit_block(&reals(&[plain("invoices", DOC_A, None, Some(json!(1)))]))
        .expect("put");
    tip.commit_block(&reals(&[plain("invoices", DOC_A, Some(0), None)]))
        .expect("delete");
    for data in [Some(json!(2)), None] {
        let w = vec![plain("invoices", DOC_A, Some(99), data)];
        assert_eq!(
            tip.commit_block(&reals(&w)),
            Err(JournalError::WriteAfterDelete)
        );
    }
}
