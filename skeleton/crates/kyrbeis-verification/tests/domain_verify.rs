//! The pipeline: V-REP.1, V-REP.2, V-REP.3, V3.4.
use crate::support::anchors::*;
use crate::support::*;
use kyrbeis_ledger::domain::journal::RevisionSeq;
use kyrbeis_verification::domain::TamperFinding as F;
use kyrbeis_verification::domain::verify::{VerifyDomainError, verify};
use kyrbeis_verification::domain::{HeaderOutcome, VerificationInputs, VerifyConfig};

fn cfg() -> VerifyConfig {
    VerifyConfig::default()
}

fn hand_built() -> VerificationInputs {
    inputs(rows(4), vec![good(2), good(4)], vec![entry(2, root(2))])
}

#[test]
fn untouched_inputs_are_clean_and_complete() {
    // proves V-REP.1
    let r = verify(&hand_built(), &cfg()).unwrap();
    assert!(r.clean() && r.complete());
    assert!(r.findings.is_empty() && r.incomplete.is_empty() && !r.truncated);
    // The real proof stamps a file hash, not a root rebuilt from rows, so the digest step
    // reports that one DigestMismatch; the anchor step must pass and leave nothing incomplete.
    let real = verify(&real_inputs(), &cfg()).unwrap();
    assert!(real.complete(), "{real:?}");
    assert!(
        !real
            .findings
            .iter()
            .any(|f| matches!(f, F::AnchorMismatch { .. } | F::AnchorMissing { .. })),
        "{real:?}"
    );
}

fn tampered() -> VerificationInputs {
    let mut revs = rows(4);
    revs[1].leaf_hash = [0; 32];
    let mut i = inputs(
        revs,
        vec![digest(4, [9; 32])],
        vec![entry(7, [3; 32]), entry(2, root(2))],
    );
    i.mirror.sort_by_key(|m| m.tree_size);
    i
}

#[test]
fn same_inputs_twice_give_equal_reports() {
    // proves V-REP.3
    let i = tampered();
    assert_eq!(verify(&i, &cfg()).unwrap(), verify(&i, &cfg()).unwrap());
}

#[test]
fn findings_from_several_steps_follow_the_report_order() {
    // proves V-REP.2
    let r = verify(&tampered(), &cfg()).unwrap();
    let f = &r.findings;
    assert!(
        matches!(
            f[0],
            F::RevisionAltered {
                seq: RevisionSeq(1),
                ..
            }
        ),
        "{f:?}"
    );
    // Sorted by tree_size: the mirror's size-2 entry has no stored digest, so it comes first.
    assert!(matches!(f[1], F::DigestMissing { tree_size: 2 }), "{f:?}");
    assert!(
        matches!(&f[2], F::DigestMismatch { digest_id, .. } if *digest_id == id(4)),
        "{f:?}"
    );
    assert!(matches!(f[3], F::DigestMissing { tree_size: 7 }), "{f:?}");
    assert!(
        matches!(
            f[4],
            F::TipRegressed {
                mirrored_size: 7,
                ..
            }
        ),
        "{f:?}"
    );
    assert_eq!(f.len(), 5, "{f:?}");
    assert!(!r.clean());
}

#[test]
fn an_incomplete_check_appends_no_finding() {
    // proves V3.4
    for outcome in [
        HeaderOutcome::Disagree,
        HeaderOutcome::Unavailable,
        HeaderOutcome::NotFound,
    ] {
        let baseline = verify(&real_inputs(), &cfg()).unwrap();
        let mut i = real_inputs();
        i.headers.insert(HEIGHT, outcome);
        let r = verify(&i, &cfg()).unwrap();
        assert_eq!(
            r.findings, baseline.findings,
            "a header problem adds no finding"
        );
        assert_eq!(r.incomplete.len(), 1);
        assert!(!r.complete());
    }
}

#[test]
fn a_runaway_gap_marks_the_report_truncated() {
    // proves V-REP.1
    let mut revs = rows(1);
    revs[0].seq = RevisionSeq(50_000);
    let r = verify(&inputs(revs, vec![], vec![]), &cfg()).unwrap();
    assert!(r.truncated && !r.complete());
}

#[test]
fn an_unreadable_clock_is_a_domain_error() {
    let mut i = hand_built();
    i.now = "yesterday".to_string();
    assert_eq!(verify(&i, &cfg()), Err(VerifyDomainError::BadClock));
}
