//! Shared test helpers: entry builder and a Vec-based reference model of the
//! publish rules, written independently of `decide()`.
#![allow(dead_code)]

use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_mirror::error::MirrorError;

/// Builds an entry for `ledger` with a deterministic digest id and issue time.
pub fn entry(ledger: &str, size: u64, root: u8, ots: Option<Vec<u8>>) -> MirrorEntry {
    MirrorEntry {
        ledger: LedgerId::new(ledger.to_string()),
        digest_id: DigestId::new(format!("d{size}")),
        tree_size: size,
        root: [root; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
        ots,
    }
}

/// Reference model of one ledger's entries: ascending by `tree_size`.
/// Applies the publish rules and returns the error a refused publish must give.
pub fn apply(model: &mut Vec<MirrorEntry>, new: &MirrorEntry) -> Result<(), MirrorError> {
    if let Some(i) = model.iter().position(|e| e.tree_size == new.tree_size) {
        let old = &model[i];
        if old == new {
            return Ok(());
        }
        let only_proof_added = old.ots.is_none()
            && new.ots.is_some()
            && old.ledger == new.ledger
            && old.digest_id == new.digest_id
            && old.root == new.root
            && old.issued_at == new.issued_at;
        if only_proof_added {
            model[i].ots = new.ots.clone();
            return Ok(());
        }
        return Err(MirrorError::Conflicting);
    }
    match model.last() {
        Some(last) if last.tree_size > new.tree_size => Err(MirrorError::NotAppend),
        _ => {
            model.push(new.clone());
            Ok(())
        }
    }
}

/// Every regular file under `dir` as (relative path, bytes), sorted by path.
pub fn snapshot_dir(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &std::path::Path, at: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        for item in std::fs::read_dir(at).unwrap() {
            let p = item.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().into_owned();
                out.push((rel, std::fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// Strategy for one entry over a small set of ledgers, sizes, roots and proofs.
pub fn entry_strategy() -> impl proptest::strategy::Strategy<Value = MirrorEntry> {
    use proptest::prelude::*;
    (
        prop::sample::select(vec!["a", "b", "c"]),
        1u64..8,
        0u8..3,
        prop::option::of(prop::collection::vec(any::<u8>(), 1..8)),
    )
        .prop_map(|(l, size, root, ots)| entry(l, size, root, ots))
}
