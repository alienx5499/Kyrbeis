//! The report of one run, with a stable order and no duplicates.
use std::collections::BTreeMap;

use kyrbeis_ledger::domain::journal::DigestId;

use super::finding::{IncompleteCheck, TamperFinding};

/// Findings and unfinished checks. `clean` and `complete` are methods, so a
/// report cannot contradict its lists.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub findings: Vec<TamperFinding>,
    pub incomplete: Vec<IncompleteCheck>,
    /// The gap list was cut short, so the run did not look at everything.
    pub truncated: bool,
}

impl Report {
    /// Sorts and dedupes `findings`. `sizes` maps a stored digest id to its
    /// `tree_size`, used to place digest findings.
    pub fn new(
        findings: Vec<TamperFinding>,
        incomplete: Vec<IncompleteCheck>,
        truncated: bool,
        sizes: &BTreeMap<DigestId, u64>,
    ) -> Self {
        Report {
            findings: sort_and_dedupe(findings, sizes),
            incomplete,
            truncated,
        }
    }

    /// True exactly when there are no findings.
    pub fn clean(&self) -> bool {
        self.findings.is_empty()
    }

    /// False while any check is unfinished or the run was cut short.
    pub fn complete(&self) -> bool {
        self.incomplete.is_empty() && !self.truncated
    }
}

/// Orders by seq, `tree_size`, digest id, then kind; a missing part sorts
/// last. Equal keys fall back to the finding's own order, then duplicates go.
pub fn sort_and_dedupe(
    mut findings: Vec<TamperFinding>,
    sizes: &BTreeMap<DigestId, u64>,
) -> Vec<TamperFinding> {
    findings.sort_by(|a, b| key(a, sizes).cmp(&key(b, sizes)).then_with(|| a.cmp(b)));
    findings.dedup();
    findings
}

type Key<'a> = ((bool, u64), (bool, u64), (bool, &'a str), u8);

fn last<T: Default>(v: Option<T>) -> (bool, T) {
    match v {
        Some(v) => (false, v),
        None => (true, T::default()),
    }
}

fn key<'a>(f: &'a TamperFinding, sizes: &BTreeMap<DigestId, u64>) -> Key<'a> {
    use TamperFinding::*;
    let by_digest = |id: &'a DigestId| {
        (
            (true, 0),
            last(sizes.get(id).copied()),
            last(Some(id.as_str())),
        )
    };
    let ((seq, size, id), kind) = match f {
        RevisionAltered { seq, .. } => (by_seq(seq.0), 0),
        RevisionMissing { seq } => (by_seq(seq.0), 1),
        RevisionInjected { seq } => (by_seq(seq.0), 2),
        DigestMismatch { digest_id, .. } => (by_digest(digest_id), 3),
        DigestMissing { tree_size } => (by_size(*tree_size), 4),
        TipRegressed { mirrored_size, .. } => (by_size(*mirrored_size), 5),
        AnchorMismatch { digest_id, .. } => (by_digest(digest_id), 6),
        AnchorMissing { digest_id } => (by_digest(digest_id), 7),
        RevisionUndecodable { seq } => (by_seq(seq.0), 8),
    };
    (seq, size, id, kind)
}

type Parts<'a> = ((bool, u64), (bool, u64), (bool, &'a str));

fn by_seq<'a>(seq: u64) -> Parts<'a> {
    (last(Some(seq)), last(None), last(None))
}

fn by_size<'a>(size: u64) -> Parts<'a> {
    (last(None), last(Some(size)), last(None))
}
