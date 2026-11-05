//! One example per JournalError variant and per adjacent pair in the JRN-10.5 order.
//! Variants already shown elsewhere are repeated here only as the one-per-variant index.
use kyrbeis_hash::HashError;
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{
    BlockHeight, DocumentId, DocumentWrite, JournalError, JournalEvent, LedgerId, LedgerTip,
    RevisionMeta, RevisionSeq, TableName, Version, WriteOp,
};
use serde_json::{Value, json};

const DOC_A: &str = "01920000-0000-7000-8000-000000000001";
const DOC_B: &str = "01920000-0000-7000-8000-000000000002";

fn table(name: &str) -> TableName {
    TableName::new(name).expect("valid table name")
}

fn w(t: &str, doc: &str, ev: Option<u64>, data: Option<Value>) -> DocumentWrite {
    DocumentWrite {
        table: table(t),
        document_id: DocumentId::new(doc).expect("valid doc id"),
        expected_version: ev.map(Version),
        op: match data {
            Some(d) => WriteOp::Put { data: d },
            None => WriteOp::Delete,
        },
        meta: RevisionMeta {
            actor: "asha".to_string(),
            reason: None,
            at: "2026-11-01T00:00:00Z".to_string(),
        },
    }
}

/// A tip with tables `invoices` and `payments`; DOC_A in invoices is deleted (version 1).
fn tip_with_deleted_a() -> LedgerTip {
    let mut tip = LedgerTip::new(LedgerId::new("demo".to_string()));
    for t in ["invoices", "payments"] {
        tip.create_table(table(t)).expect("table");
    }
    tip.commit_block(&[w("invoices", DOC_A, None, Some(json!(1)))])
        .expect("put");
    tip.commit_block(&[w("invoices", DOC_A, Some(0), None)])
        .expect("delete");
    tip
}

fn commit_err(tip: &mut LedgerTip, block: &[DocumentWrite]) -> JournalError {
    tip.commit_block(block).expect_err("block must fail")
}

// JRN-10.1, 10.2, 10.3, 10.4, 7.2, 7.3, 6.3, 9.3, 8.2, 1.2: one example per variant
#[test]
fn every_variant_is_reachable_from_the_public_api() {
    let mut tip = tip_with_deleted_a();
    assert_eq!(commit_err(&mut tip, &[]), JournalError::EmptyBlock);
    let unknown = [w("ghost", DOC_B, None, Some(json!(1)))];
    assert_eq!(commit_err(&mut tip, &unknown), JournalError::UnknownTable);
    assert_eq!(
        tip.create_table(table("invoices")),
        Err(JournalError::TableExists)
    );
    assert_eq!(
        TableName::new("Bad-Name"),
        Err(JournalError::InvalidTableName)
    );
    let conflict = [w("payments", DOC_B, Some(3), Some(json!(1)))];
    assert_eq!(
        commit_err(&mut tip, &conflict),
        JournalError::VersionConflict
    );
    let after = [w("invoices", DOC_A, Some(1), Some(json!(1)))];
    assert_eq!(commit_err(&mut tip, &after), JournalError::WriteAfterDelete);
    let missing = [w("payments", DOC_B, None, None)];
    assert_eq!(commit_err(&mut tip, &missing), JournalError::DeleteMissing);
    let dup = [
        w("payments", DOC_B, None, Some(json!(1))),
        w("payments", DOC_B, None, Some(json!(2))),
    ];
    assert_eq!(
        commit_err(&mut tip, &dup),
        JournalError::DuplicateDocumentInBlock
    );
    let fresh = LedgerTip::new(LedgerId::new("empty".to_string()));
    assert_eq!(fresh.issue_digest("t"), Err(JournalError::EmptyLedger));
    let float = [w("payments", DOC_B, None, Some(json!({"f": 1.5})))];
    assert_eq!(
        commit_err(&mut tip, &float),
        JournalError::Hash(HashError::FloatNotAllowed)
    );
    // Merkle(..) is not reachable through a consistent tip; the unit test
    // `root_at_failure_maps_to_merkle` in digest.rs covers JRN-8.3.
}

// JRN-10.5: EmptyBlock first. An empty block has no writes, so no later check can compete.
#[test]
fn empty_block_is_reported_before_everything_else() {
    let mut tip = tip_with_deleted_a();
    assert_eq!(commit_err(&mut tip, &[]), JournalError::EmptyBlock);
}

// JRN-10.5: DuplicateDocumentInBlock before UnknownTable
#[test]
fn duplicate_is_reported_before_unknown_table() {
    let mut tip = tip_with_deleted_a();
    let block = [
        w("ghost", DOC_B, None, Some(json!(1))),
        w("ghost", DOC_B, None, Some(json!(2))),
    ];
    assert_eq!(
        commit_err(&mut tip, &block),
        JournalError::DuplicateDocumentInBlock
    );
    // The duplicate sits after an earlier write that already fails per-write checks.
    let block = [
        w("ghost", DOC_B, None, Some(json!(1))),
        w("payments", DOC_B, None, Some(json!(1))),
        w("payments", DOC_B, None, Some(json!(2))),
    ];
    assert_eq!(
        commit_err(&mut tip, &block),
        JournalError::DuplicateDocumentInBlock
    );
}

// JRN-10.5: per write in order, UnknownTable before WriteAfterDelete
#[test]
fn unknown_table_is_reported_before_write_after_delete() {
    let mut tip = tip_with_deleted_a();
    let bad_table = w("ghost", DOC_B, None, Some(json!(1)));
    let after_delete = w("invoices", DOC_A, Some(1), Some(json!(1)));
    assert_eq!(
        commit_err(&mut tip, &[bad_table.clone(), after_delete.clone()]),
        JournalError::UnknownTable
    );
    assert_eq!(
        commit_err(&mut tip, &[after_delete, bad_table]),
        JournalError::WriteAfterDelete
    );
}

// JRN-7.4, 10.5: WriteAfterDelete and DeleteMissing before VersionConflict
#[test]
fn delete_rules_are_reported_before_version_conflict() {
    let mut tip = tip_with_deleted_a();
    let wrong = Some(99);
    let after = w("invoices", DOC_A, wrong, Some(json!(1)));
    assert_eq!(
        commit_err(&mut tip, &[after]),
        JournalError::WriteAfterDelete
    );
    let after_del = w("invoices", DOC_A, wrong, None);
    assert_eq!(
        commit_err(&mut tip, &[after_del]),
        JournalError::WriteAfterDelete
    );
    let missing = w("payments", DOC_B, wrong, None);
    assert_eq!(
        commit_err(&mut tip, &[missing]),
        JournalError::DeleteMissing
    );
    // A Put of a missing document with a wrong version is only a VersionConflict.
    let put = w("payments", DOC_B, wrong, Some(json!(1)));
    assert_eq!(commit_err(&mut tip, &[put]), JournalError::VersionConflict);
}

// JRN-10.5: VersionConflict before Hash, within one write and across writes
#[test]
fn version_conflict_is_reported_before_hash() {
    let mut tip = tip_with_deleted_a();
    let float = json!({"f": 1.5});
    let both = w("payments", DOC_B, Some(4), Some(float.clone()));
    assert_eq!(commit_err(&mut tip, &[both]), JournalError::VersionConflict);
    let hash_first = w("payments", DOC_B, None, Some(float));
    let conflict_second = w("invoices", DOC_B, Some(4), Some(json!(1)));
    assert_eq!(
        commit_err(&mut tip, &[hash_first, conflict_second]),
        JournalError::Hash(HashError::FloatNotAllowed)
    );
}

// JRN-10.4: TableExists leaves every field of the tip unchanged, even after commits
#[test]
fn table_exists_leaves_the_whole_tip_unchanged() {
    let mut tip = tip_with_deleted_a();
    tip.commit_block(&[w("payments", DOC_B, None, Some(json!("x")))])
        .expect("put");
    let leaves = tip.tree().size();
    let root = tip.tree().root_at(leaves).expect("root");
    let (seq, height) = (tip.next_seq(), tip.next_height());
    let (tables, current) = (tip.tables().clone(), tip.current().clone());
    assert_eq!(
        tip.create_table(table("payments")),
        Err(JournalError::TableExists)
    );
    assert_eq!((tip.next_seq(), tip.next_height()), (seq, height));
    assert_eq!(tip.tables(), &tables);
    assert_eq!(tip.current(), &current);
    assert_eq!(tip.tree().size(), leaves);
    assert_eq!(tip.tree().root_at(leaves), Ok(root));
    assert_ne!(tip.tree(), &MerkleTree::new());
}

// JRN-11.1: a fresh table yields exactly TableCreated and no revision
#[test]
fn create_table_event_carries_the_table_and_adds_no_revision() {
    let mut tip = LedgerTip::new(LedgerId::new("demo".to_string()));
    assert_eq!(
        tip.create_table(table("notes")),
        Ok(JournalEvent::TableCreated {
            table: table("notes")
        })
    );
    assert_eq!(tip.next_seq(), 0);
    assert_eq!(tip.next_height(), 0);
}

// JRN-11.2: BlockCommitted first, then RevisionAppended in seq order, fields equal the block's
#[test]
fn events_are_block_committed_then_revisions_in_seq_order() {
    let mut tip = tip_with_deleted_a(); // seqs 0 and 1 used, height 2 next
    let block = [
        w("payments", DOC_B, None, Some(json!(1))),
        w("invoices", DOC_B, None, Some(json!(2))),
    ];
    let c = tip.commit_block(&block).expect("commit");
    assert_eq!(c.events.len(), 3);
    assert_eq!(
        c.events[0],
        JournalEvent::BlockCommitted {
            height: BlockHeight(2),
            first_seq: RevisionSeq(2),
            last_seq: RevisionSeq(3),
        }
    );
    for (i, ev) in c.events[1..].iter().enumerate() {
        let r = &c.revisions[i];
        assert_eq!(r.seq, RevisionSeq(2 + i as u64));
        assert_eq!(
            ev,
            &JournalEvent::RevisionAppended {
                seq: r.seq,
                table: r.table.clone(),
                document_id: r.document_id.clone(),
                version: Version(0),
                leaf_hash: r.leaf_hash,
            }
        );
    }
}
