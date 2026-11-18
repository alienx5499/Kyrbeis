//! Revision checks: altered, missing and injected rows, from the rows alone.
use std::collections::{BTreeMap, BTreeSet};

use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::domain::journal::{RevisionRecord, RevisionSeq};
use serde_json::Value;

use super::finding::TamperFinding;

/// Most `RevisionMissing` findings one run lists. A forged seq of 10^12 would
/// otherwise ask for 10^12 findings.
pub const GAP_CAP: usize = 10_000;

/// Row-level findings, and whether the gap list was cut short.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RevisionChecks {
    pub findings: Vec<TamperFinding>,
    pub truncated: bool,
}

/// Checks every row against its own bytes, then looks for gaps and extra rows.
/// Rows past the newest digest and mirror entry are not judged here, so they
/// give no finding.
pub fn check_revisions(revisions: &[RevisionRecord]) -> RevisionChecks {
    check_revisions_with(revisions, &[])
}

/// As `check_revisions`, with the seqs of stored rows that could not be decoded:
/// each is named, and counts as present so no `RevisionMissing` is added for it.
pub fn check_revisions_with(
    revisions: &[RevisionRecord],
    undecodable: &[RevisionSeq],
) -> RevisionChecks {
    let mut findings: Vec<TamperFinding> = undecodable
        .iter()
        .map(|&seq| TamperFinding::RevisionUndecodable { seq })
        .collect();
    for r in revisions {
        if let Some(f) = altered(r) {
            findings.push(f);
        }
    }
    findings.extend(injected(revisions));
    let truncated = missing(revisions, undecodable, &mut findings);
    RevisionChecks {
        findings,
        truncated,
    }
}

/// The fields a row's bytes claim, when the bytes decode.
struct Claim {
    seq: Option<u64>,
    table: Option<String>,
    document_id: Option<String>,
    version: Option<u64>,
}

fn decode(bytes: &[u8]) -> Option<Claim> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    Some(Claim {
        seq: v.get("seq").and_then(Value::as_u64),
        table: text("table"),
        document_id: text("document_id"),
        version: v.get("version").and_then(Value::as_u64),
    })
}

fn altered(r: &RevisionRecord) -> Option<TamperFinding> {
    let expected_leaf = leaf_hash(&r.canonical_bytes);
    let columns_match = decode(&r.canonical_bytes).is_some_and(|c| {
        c.seq == Some(r.seq.0)
            && c.table.as_deref() == Some(r.table.as_str())
            && c.document_id.as_deref() == Some(r.document_id.as_str())
            && c.version == Some(r.version.0)
    });
    if columns_match && expected_leaf == r.leaf_hash {
        return None;
    }
    Some(TamperFinding::RevisionAltered {
        seq: r.seq,
        table: r.table.clone(),
        document_id: r.document_id.clone(),
        version: r.version,
        expected_leaf,
        actual_leaf: r.leaf_hash,
    })
}

/// A row claims the seq in its bytes when they decode, else its column seq.
fn claimed_seq(r: &RevisionRecord) -> u64 {
    decode(&r.canonical_bytes)
        .and_then(|c| c.seq)
        .unwrap_or(r.seq.0)
}

/// Every row but the first (by column seq) of a group claiming one seq.
fn injected(revisions: &[RevisionRecord]) -> Vec<TamperFinding> {
    let mut groups: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for r in revisions {
        groups.entry(claimed_seq(r)).or_default().push(r.seq.0);
    }
    let mut out = Vec::new();
    for (claimed, mut columns) in groups {
        columns.sort_unstable();
        for _ in columns.iter().skip(1) {
            out.push(TamperFinding::RevisionInjected {
                seq: RevisionSeq(claimed),
            });
        }
    }
    out
}

/// Appends `RevisionMissing` for each absent seq up to the highest column seq,
/// walking present seqs so work never depends on a seq's value. Returns true
/// when the cap cut the list short.
fn missing(
    revisions: &[RevisionRecord],
    undecodable: &[RevisionSeq],
    out: &mut Vec<TamperFinding>,
) -> bool {
    let present: BTreeSet<u64> = revisions
        .iter()
        .map(|r| r.seq.0)
        .chain(undecodable.iter().map(|s| s.0))
        .collect();
    let mut listed = 0usize;
    let mut next = 0u64;
    for &seq in &present {
        for gap in next..seq {
            if listed == GAP_CAP {
                return true;
            }
            out.push(TamperFinding::RevisionMissing {
                seq: RevisionSeq(gap),
            });
            listed += 1;
        }
        next = seq.saturating_add(1);
    }
    false
}
