//! Report shape and order: V-REP.1, V-REP.2, V-AMS.4, V3.3.
use std::collections::BTreeMap;

use kyrbeis_ledger::domain::journal::{DigestId, DocumentId, RevisionSeq, TableName, Version};
use kyrbeis_verification::domain::{
    IncompleteCheck, IncompleteReason, Report, TamperFinding as F, VerifyConfig,
};

fn did(s: &str) -> DigestId {
    DigestId::new(s.to_string())
}

fn altered(seq: u64, leaf: u8) -> F {
    F::RevisionAltered {
        seq: RevisionSeq(seq),
        table: TableName::new("t").unwrap(),
        document_id: DocumentId::new("00000000-0000-4000-8000-000000000001").unwrap(),
        version: Version(0),
        expected_leaf: [leaf; 32],
        actual_leaf: [0; 32],
    }
}

fn mismatch(id: &str) -> F {
    F::DigestMismatch {
        digest_id: did(id),
        expected_root: [1; 32],
        actual_root: [2; 32],
    }
}

fn sizes() -> BTreeMap<DigestId, u64> {
    BTreeMap::from([(did("d1"), 2), (did("d2"), 4), (did("d3"), 4)])
}

fn check() -> IncompleteCheck {
    IncompleteCheck {
        digest_id: did("d1"),
        bitcoin_height: 7,
        reason: IncompleteReason::HeadersDisagree,
    }
}

#[test]
fn clean_exactly_when_findings_empty() {
    let none = Report::new(vec![], vec![], false, &sizes());
    assert!(none.clean());
    let some = Report::new(
        vec![F::DigestMissing { tree_size: 1 }],
        vec![],
        false,
        &sizes(),
    );
    assert!(!some.clean());
    // Incomplete checks and truncation never make a report unclean.
    assert!(Report::new(vec![], vec![check()], true, &sizes()).clean());
}

#[test]
fn complete_false_with_incomplete_check_or_truncated() {
    assert!(Report::new(vec![], vec![], false, &sizes()).complete());
    assert!(!Report::new(vec![], vec![check()], false, &sizes()).complete());
    assert!(!Report::new(vec![], vec![], true, &sizes()).complete());
}

#[test]
fn sorted_by_seq_then_size_then_digest_id_then_kind() {
    let input = vec![
        F::AnchorMissing {
            digest_id: did("d2"),
        },
        F::DigestMissing { tree_size: 9 },
        mismatch("d3"),
        mismatch("d2"),
        F::AnchorMismatch {
            digest_id: did("d2"),
            bitcoin_height: 1,
        },
        F::RevisionInjected {
            seq: RevisionSeq(3),
        },
        F::RevisionMissing {
            seq: RevisionSeq(3),
        },
        altered(3, 1),
        altered(1, 1),
        F::TipRegressed {
            mirrored_size: 2,
            stored_size: 1,
        },
        mismatch("d1"),
        mismatch("unknown"),
    ];
    let r = Report::new(input, vec![], false, &sizes());
    let expected = vec![
        altered(1, 1),
        altered(3, 1),
        F::RevisionMissing {
            seq: RevisionSeq(3),
        },
        F::RevisionInjected {
            seq: RevisionSeq(3),
        },
        mismatch("d1"),
        F::TipRegressed {
            mirrored_size: 2,
            stored_size: 1,
        },
        mismatch("d2"),
        F::AnchorMismatch {
            digest_id: did("d2"),
            bitcoin_height: 1,
        },
        F::AnchorMissing {
            digest_id: did("d2"),
        },
        mismatch("d3"),
        F::DigestMissing { tree_size: 9 },
        mismatch("unknown"),
    ];
    assert_eq!(r.findings, expected);
}

#[test]
fn input_order_does_not_change_the_report() {
    let a = vec![altered(2, 1), altered(2, 5), mismatch("d1")];
    let mut b = a.clone();
    b.reverse();
    assert_eq!(
        Report::new(a, vec![], false, &sizes()),
        Report::new(b, vec![], false, &sizes())
    );
}

#[test]
fn duplicates_are_removed_but_distinct_findings_stay() {
    let input = vec![
        mismatch("d1"),
        altered(1, 1),
        mismatch("d1"),
        altered(1, 2),
        altered(1, 1),
    ];
    let r = Report::new(input, vec![], false, &sizes());
    assert_eq!(
        r.findings,
        vec![altered(1, 1), altered(1, 2), mismatch("d1")]
    );
}

#[test]
fn default_window_is_six_hours() {
    assert_eq!(VerifyConfig::default().window_secs, 6 * 3600);
}

#[test]
fn undecodable_sorts_after_every_existing_kind_at_its_seq() {
    // proves T14.1 (new sort key 8; no existing key moves)
    let undecodable = F::RevisionUndecodable {
        seq: RevisionSeq(1),
    };
    let others = [
        altered(1, 9),
        F::RevisionMissing {
            seq: RevisionSeq(1),
        },
        F::RevisionInjected {
            seq: RevisionSeq(1),
        },
    ];
    let mut input = vec![undecodable.clone()];
    input.extend(others.iter().cloned());
    let report = Report::new(input, vec![], false, &sizes());
    let mut want = others.to_vec();
    want.push(undecodable);
    assert_eq!(report.findings, want);
}
