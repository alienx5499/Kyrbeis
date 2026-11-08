//! Revision checks: V-ALT.1, V-ALT.2, V-GAP.1, V-GAP.2, V-GAP.3, V2.1.
mod support;
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::domain::journal::{DocumentId, RevisionSeq, TableName, Version};
use kyrbeis_verification::domain::TamperFinding as F;
use kyrbeis_verification::domain::revisions::{GAP_CAP, check_revisions};
use support::revision_rows::*;
#[test]
fn untouched_rows_give_no_finding() {
    let out = check_revisions(&rows(5));
    assert!(out.findings.is_empty());
    assert!(!out.truncated);
}

#[test]
fn empty_journal_gives_no_finding() {
    let out = check_revisions(&[]);
    assert!(out.findings.is_empty());
    assert!(!out.truncated);
}

#[test]
fn edited_bytes_are_altered_with_both_leaves() {
    let mut r = rows(3);
    let original = r[1].leaf_hash;
    r[1].canonical_bytes[10] ^= 1;
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    match &out.findings[0] {
        F::RevisionAltered {
            seq,
            table,
            document_id,
            version,
            expected_leaf,
            actual_leaf,
        } => {
            assert_eq!(seq.0, 1);
            assert_eq!(table.as_str(), "t");
            assert_eq!(document_id.as_str(), DOC);
            assert_eq!(version.0, 1);
            assert_eq!(*expected_leaf, leaf_hash(&r[1].canonical_bytes));
            assert_eq!(*actual_leaf, original);
            assert_ne!(expected_leaf, actual_leaf);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn edited_stored_leaf_is_altered() {
    let mut r = rows(3);
    let good = r[2].leaf_hash;
    r[2].leaf_hash[0] ^= 0x80;
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    match &out.findings[0] {
        F::RevisionAltered {
            seq,
            expected_leaf,
            actual_leaf,
            ..
        } => {
            assert_eq!(seq.0, 2);
            assert_eq!(*expected_leaf, good);
            assert_eq!(*actual_leaf, r[2].leaf_hash);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn table_column_differing_from_bytes_is_altered() {
    let mut r = rows(2);
    r[0].table = TableName::new("other").unwrap();
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    assert!(is_altered(&out.findings[0], 0));
}

#[test]
fn document_id_column_differing_from_bytes_is_altered() {
    let mut r = rows(2);
    r[1].document_id = DocumentId::new("00000000-0000-4000-8000-000000000002").unwrap();
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    assert!(is_altered(&out.findings[0], 1));
}

#[test]
fn version_column_differing_from_bytes_is_altered() {
    let mut r = rows(2);
    r[1].version = Version(9);
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    assert!(is_altered(&out.findings[0], 1));
}

#[test]
fn seq_column_differing_from_bytes_is_altered_even_with_a_matching_leaf() {
    // The row sits at column seq 1 but its bytes (and leaf) say seq 0 of a
    // different document version: only the column comparison can catch it.
    let mut r = rows(2);
    r[1].canonical_bytes = bytes_for(7, "t", DOC, 1);
    r[1].leaf_hash = leaf_hash(&r[1].canonical_bytes);
    let out = check_revisions(&r);
    assert!(out.findings.iter().any(|f| is_altered(f, 1)));
}

#[test]
fn undecodable_body_is_altered_with_a_matching_leaf() {
    let mut r = rows(2);
    r[0].canonical_bytes = b"not json".to_vec();
    r[0].leaf_hash = leaf_hash(&r[0].canonical_bytes);
    let out = check_revisions(&r);
    assert_eq!(out.findings.len(), 1);
    match &out.findings[0] {
        F::RevisionAltered {
            seq,
            expected_leaf,
            actual_leaf,
            ..
        } => {
            assert_eq!(seq.0, 0);
            assert_eq!(expected_leaf, actual_leaf);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn missing_seq_in_the_middle_is_reported() {
    let mut r = rows(5);
    r.remove(2);
    let out = check_revisions(&r);
    assert_eq!(
        out.findings,
        vec![F::RevisionMissing {
            seq: RevisionSeq(2)
        }]
    );
}

#[test]
fn every_missing_seq_is_reported_once() {
    let r = vec![row(0), row(3), row(4), row(7)];
    let out = check_revisions(&r);
    let want: Vec<F> = [1, 2, 5, 6]
        .iter()
        .map(|s| F::RevisionMissing {
            seq: RevisionSeq(*s),
        })
        .collect();
    assert_eq!(out.findings, want);
    assert!(!out.truncated);
}

#[test]
fn row_order_does_not_matter() {
    let mut r = rows(6);
    r.remove(3);
    let sorted = check_revisions(&r);
    r.reverse();
    let reversed = check_revisions(&r);
    assert_eq!(sorted.findings, reversed.findings);
}

#[test]
fn duplicate_claimed_seq_names_the_extra_row_once() {
    // Two rows claim seq 2: the original and a forged copy under column seq 3.
    let mut r = rows(4);
    let mut forged = row(2);
    forged.seq = RevisionSeq(3);
    r[3] = forged;
    let out = check_revisions(&r);
    let injected: Vec<_> = out
        .findings
        .iter()
        .filter(|f| matches!(f, F::RevisionInjected { .. }))
        .collect();
    assert_eq!(
        injected,
        vec![&F::RevisionInjected {
            seq: RevisionSeq(2)
        }]
    );
    // The forged row's bytes claim seq 2 while its column says 3.
    assert!(out.findings.iter().any(|f| is_altered(f, 3)));
}

#[test]
fn three_rows_claiming_one_seq_give_one_finding_per_extra_row() {
    let mut r = rows(4);
    let mut a = row(1);
    a.seq = RevisionSeq(2);
    let mut b = row(1);
    b.seq = RevisionSeq(3);
    r[2] = a;
    r[3] = b;
    let out = check_revisions(&r);
    let n = out
        .findings
        .iter()
        .filter(|f| {
            **f == F::RevisionInjected {
                seq: RevisionSeq(1),
            }
        })
        .count();
    assert_eq!(n, 2);
}

#[test]
fn gap_list_stops_at_the_cap_and_sets_truncated() {
    let cap = GAP_CAP as u64;
    // Seqs 1..=cap are missing: exactly the cap, still complete.
    let exact = check_revisions(&[row(0), row(cap + 1)]);
    assert_eq!(exact.findings.len(), GAP_CAP);
    assert!(!exact.truncated);
    // One more missing seq tips it over.
    let over = check_revisions(&[row(0), row(cap + 2)]);
    assert_eq!(over.findings.len(), GAP_CAP);
    assert!(over.truncated);
}

#[test]
fn a_huge_seq_does_not_allocate_or_loop_per_seq() {
    let out = check_revisions(&[row(0), row(1_000_000_000_000)]);
    assert!(out.truncated);
    assert!(
        out.findings
            .iter()
            .filter(|f| matches!(f, F::RevisionMissing { .. }))
            .count()
            <= GAP_CAP
    );
}

#[test]
fn rows_past_any_digest_or_mirror_entry_give_no_finding() {
    // The check sees rows only, so a long, untouched tail is accepted (V-GAP.3).
    let out = check_revisions(&rows(40));
    assert!(out.findings.is_empty());
}
