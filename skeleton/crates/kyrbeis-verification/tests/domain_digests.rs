//! Digest, mirror and tip checks: V-DIG.1-4, V-DMS.1-2, V-TIP.1, V-GAP.4, V2.1.

use crate::support::*;
use kyrbeis_ledger::domain::journal::RevisionSeq;
use kyrbeis_verification::domain::TamperFinding as F;
use kyrbeis_verification::domain::digests::check_digests;

#[test]
fn matching_digests_and_mirror_give_no_finding() {
    let i = inputs(
        rows(4),
        vec![good(2), good(4)],
        vec![entry(2, root(2)), entry(4, root(4))],
    );
    assert!(check_digests(&i, &[]).is_empty());
}

#[test]
fn root_mismatch_reports_rebuilt_and_stored_roots() {
    // proves V-DIG.1, V-DIG.2
    let i = inputs(rows(4), vec![digest(4, [9; 32])], vec![]);
    assert_eq!(
        check_digests(&i, &[]),
        vec![F::DigestMismatch {
            digest_id: id(4),
            expected_root: root(4),
            actual_root: [9; 32],
        }]
    );
}

#[test]
fn fewer_revisions_than_tree_size_expects_the_stored_root() {
    // proves V-DIG.3
    let stored = root(5);
    let i = inputs(rows(3), vec![digest(5, stored)], vec![]);
    assert_eq!(
        check_digests(&i, &[]),
        vec![F::DigestMismatch {
            digest_id: id(5),
            expected_root: stored,
            actual_root: stored,
        }]
    );
}

#[test]
fn a_gap_in_the_seqs_counts_as_fewer_revisions() {
    // proves V-DIG.3
    let mut r = rows(4);
    r.remove(1);
    let i = inputs(r, vec![good(4)], vec![]);
    assert_eq!(mismatches_for(&check_digests(&i, &[]), &id(4)), 1);
}

#[test]
fn consistency_failure_marks_the_later_digest_once() {
    // proves V-DIG.4: the earlier root is wrong, the later one is right.
    let i = inputs(rows(4), vec![digest(2, [7; 32]), good(4)], vec![]);
    let out = check_digests(&i, &[]);
    assert_eq!(mismatches_for(&out, &id(2)), 1);
    assert_eq!(mismatches_for(&out, &id(4)), 1);
}

#[test]
fn consistency_failure_adds_nothing_when_the_later_digest_already_differs() {
    // proves V-DIG.4
    let i = inputs(
        rows(4),
        vec![digest(2, [7; 32]), digest(4, [8; 32])],
        vec![],
    );
    let out = check_digests(&i, &[]);
    assert_eq!(mismatches_for(&out, &id(2)), 1);
    assert_eq!(mismatches_for(&out, &id(4)), 1);
}

#[test]
fn consistency_break_names_the_lowest_seq_only_the_later_digest_covers() {
    // proves V-GAP.4: digest 2 matches, digest 4 does not, no revision finding.
    let i = inputs(rows(4), vec![good(2), digest(4, [9; 32])], vec![]);
    let out = check_digests(&i, &[]);
    assert_eq!(mismatches_for(&out, &id(4)), 1);
    assert!(out.contains(&injected(2)));
    assert_eq!(out.len(), 2);
}

#[test]
fn no_matching_digest_below_means_no_injected_finding() {
    // proves V-GAP.4
    let i = inputs(
        rows(4),
        vec![digest(2, [7; 32]), digest(4, [8; 32])],
        vec![],
    );
    assert!(
        !check_digests(&i, &[])
            .iter()
            .any(|f| matches!(f, F::RevisionInjected { .. }))
    );
}

#[test]
fn revision_finding_inside_the_range_explains_the_break() {
    // proves V-GAP.4: the range is [2, 4); both ends of it are tested.
    for seq in [2, 3] {
        let given = [F::RevisionMissing {
            seq: RevisionSeq(seq),
        }];
        let i = inputs(rows(4), vec![good(2), digest(4, [9; 32])], vec![]);
        let out = check_digests(&i, &given);
        assert!(!out.iter().any(|f| matches!(f, F::RevisionInjected { .. })));
    }
}

#[test]
fn revision_finding_outside_the_range_does_not_explain_the_break() {
    // proves V-GAP.4
    for seq in [1, 4] {
        let given = [F::RevisionMissing {
            seq: RevisionSeq(seq),
        }];
        let i = inputs(rows(4), vec![good(2), digest(4, [9; 32])], vec![]);
        assert!(check_digests(&i, &given).contains(&injected(2)));
    }
}

#[test]
fn mirror_entry_without_a_stored_digest_is_missing() {
    // proves V-DMS.1
    let i = inputs(rows(4), vec![good(2)], vec![entry(3, root(3))]);
    assert_eq!(
        check_digests(&i, &[]),
        vec![F::DigestMissing { tree_size: 3 }]
    );
}

#[test]
fn mirror_root_differing_from_the_stored_root_is_a_mismatch() {
    // proves V-DMS.2: actual_root comes from the mirror.
    let i = inputs(rows(4), vec![good(4)], vec![entry(4, [5; 32])]);
    assert_eq!(
        check_digests(&i, &[]),
        vec![F::DigestMismatch {
            digest_id: id(4),
            expected_root: root(4),
            actual_root: [5; 32],
        }]
    );
}

#[test]
fn tip_regressed_when_a_mirror_entry_covers_the_cut_part() {
    // proves V-TIP.1
    let i = inputs(rows(2), vec![good(2)], vec![entry(4, root(4))]);
    let out = check_digests(&i, &[]);
    assert!(out.contains(&F::TipRegressed {
        mirrored_size: 4,
        stored_size: 2,
    }));
    assert!(out.contains(&F::DigestMissing { tree_size: 4 }));
}

#[test]
fn no_tip_regression_without_a_covering_mirror_entry() {
    // proves V-TIP.1: the cut tail shows only as a digest mismatch.
    let i = inputs(
        rows(2),
        vec![good(2), digest(4, root(4))],
        vec![entry(2, root(2))],
    );
    let out = check_digests(&i, &[]);
    assert!(!out.iter().any(|f| matches!(f, F::TipRegressed { .. })));
    assert_eq!(mismatches_for(&out, &id(4)), 1);
}

#[test]
fn tip_equal_to_the_largest_mirrored_size_is_not_regressed() {
    // proves V-TIP.1
    let i = inputs(rows(4), vec![good(4)], vec![entry(4, root(4))]);
    assert!(check_digests(&i, &[]).is_empty());
}

#[test]
fn altered_leaf_changes_the_rebuilt_root() {
    // proves V2.1: the root is rebuilt from bytes, not from the stored leaf.
    let mut r = rows(3);
    r[1].canonical_bytes.push(b' ');
    let i = inputs(r, vec![good(3)], vec![]);
    assert_eq!(mismatches_for(&check_digests(&i, &[]), &id(3)), 1);
}

#[test]
fn tail_cut_past_an_intact_digest_is_not_labelled_an_injection() {
    // Rows 0..3 remain; digest 2 still matches, digest 4 covers rows that were cut off.
    let i = inputs(rows(3), vec![good(2), digest(4, root(4))], vec![]);
    let out = check_digests(&i, &[]);
    assert_eq!(mismatches_for(&out, &good(4).0), 1, "{out:?}");
    assert!(
        !out.iter().any(|f| matches!(f, F::RevisionInjected { .. })),
        "{out:?}"
    );
}

#[test]
fn changed_digest_proven_by_the_mirror_is_one_mismatch_and_no_injection() {
    // The rows rebuild the mirrored root, so the stored digest is what changed.
    let i = inputs(
        rows(4),
        vec![good(2), digest(4, [9; 32])],
        vec![entry(2, root(2)), entry(4, root(4))],
    );
    assert_eq!(
        check_digests(&i, &[]),
        vec![F::DigestMismatch {
            digest_id: id(4),
            expected_root: root(4),
            actual_root: [9; 32],
        }]
    );
}

#[test]
fn mirror_agreeing_with_the_stored_digest_keeps_the_injection() {
    // The mirror backs the stored root, so the rows are what changed.
    let i = inputs(
        rows(4),
        vec![good(2), digest(4, [9; 32])],
        vec![entry(2, root(2)), entry(4, [9; 32])],
    );
    assert!(check_digests(&i, &[]).contains(&injected(2)));
}
