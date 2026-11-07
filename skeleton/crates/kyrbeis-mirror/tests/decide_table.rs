//! One example per `decide` row. proves MIR-2.1, MIR-2.2, MIR-3.1, MIR-3.2, TST-1.6

use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_mirror::decide::{Plan, decide};
use kyrbeis_mirror::error::MirrorError;

fn entry(size: u64, root: u8, ots: Option<Vec<u8>>) -> MirrorEntry {
    MirrorEntry {
        ledger: LedgerId::new("books".to_string()),
        digest_id: DigestId::new(format!("d{size}")),
        tree_size: size,
        root: [root; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
        ots,
    }
}

#[test]
fn identical_same_size_is_no_change() {
    let old = entry(5, 1, Some(vec![1, 2]));
    let new = old.clone();
    assert_eq!(decide(Some(&old), Some(&old), &new), Ok(Plan::NoChange));
}

#[test]
fn identical_without_proof_is_no_change() {
    let old = entry(5, 1, None);
    assert_eq!(
        decide(Some(&old), Some(&old), &old.clone()),
        Ok(Plan::NoChange)
    );
}

#[test]
fn proof_added_is_add_proof() {
    let old = entry(5, 1, None);
    let new = entry(5, 1, Some(vec![9]));
    assert_eq!(decide(Some(&old), Some(&old), &new), Ok(Plan::AddProof));
}

#[test]
fn proof_added_but_root_differs_is_conflicting() {
    let old = entry(5, 1, None);
    let new = entry(5, 2, Some(vec![9]));
    assert_eq!(
        decide(Some(&old), Some(&old), &new),
        Err(MirrorError::Conflicting)
    );
}

#[test]
fn changed_proof_is_conflicting() {
    let old = entry(5, 1, Some(vec![1]));
    let new = entry(5, 1, Some(vec![2]));
    assert_eq!(
        decide(Some(&old), Some(&old), &new),
        Err(MirrorError::Conflicting)
    );
}

#[test]
fn removed_proof_is_conflicting() {
    let old = entry(5, 1, Some(vec![1]));
    let new = entry(5, 1, None);
    assert_eq!(
        decide(Some(&old), Some(&old), &new),
        Err(MirrorError::Conflicting)
    );
}

#[test]
fn same_size_different_root_is_conflicting() {
    let old = entry(5, 1, None);
    let new = entry(5, 2, None);
    assert_eq!(
        decide(Some(&old), Some(&old), &new),
        Err(MirrorError::Conflicting)
    );
}

#[test]
fn empty_mirror_appends() {
    assert_eq!(decide(None, None, &entry(1, 1, None)), Ok(Plan::Append));
}

#[test]
fn larger_size_appends() {
    let latest = entry(5, 1, None);
    assert_eq!(
        decide(Some(&latest), None, &entry(6, 2, None)),
        Ok(Plan::Append)
    );
}

#[test]
fn smaller_size_is_not_append() {
    let latest = entry(5, 1, None);
    assert_eq!(
        decide(Some(&latest), None, &entry(4, 2, None)),
        Err(MirrorError::NotAppend)
    );
}
