//! Digest checks: rebuilt roots, consistency, the mirror, the tip and the
//! consistency-break localisation.
use std::collections::{BTreeMap, BTreeSet};

use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, RevisionRecord};
use kyrbeis_ledger::domain::merkle::{Frontier, MerkleTree, verify_consistency};

use super::finding::TamperFinding;
use super::inputs::VerificationInputs;

/// Digest-level findings. `revision_findings` are the row-level findings of the
/// same run; they decide whether a consistency break still needs a label.
pub fn check_digests(
    inputs: &VerificationInputs,
    revision_findings: &[TamperFinding],
) -> Vec<TamperFinding> {
    let leaves = recomputed_leaves(&inputs.revisions);
    let mut order: Vec<usize> = (0..inputs.digests.len()).collect();
    order.sort_by_key(|&i| inputs.digests[i].1.tree_size);
    let sizes: BTreeSet<u64> = inputs.digests.iter().map(|(_, d)| d.tree_size).collect();
    let roots = roots_at(&leaves, &sizes);
    let tree = MerkleTree::from_leaves(leaves);

    let mut bad: BTreeSet<usize> = BTreeSet::new();
    let mut findings = Vec::new();
    let mut rebuilt: BTreeMap<usize, Hash> = BTreeMap::new();
    for &i in &order {
        let (id, d) = &inputs.digests[i];
        match roots.get(&d.tree_size).copied() {
            Some(root) if root == d.root => {
                rebuilt.insert(i, root);
            }
            Some(root) => {
                bad.insert(i);
                findings.push(mismatch(id, root, d.root));
            }
            // Fewer revisions than `tree_size`: no root can be rebuilt.
            None => {
                bad.insert(i);
                findings.push(mismatch(id, d.root, d.root));
            }
        }
    }
    let first_bad = order.iter().copied().find(|i| bad.contains(i));
    consistency(inputs, &tree, &order, &rebuilt, &mut bad, &mut findings);
    if let Some(i) = first_bad {
        findings.extend(localise(
            inputs,
            &tree,
            &order,
            &rebuilt,
            i,
            revision_findings,
        ));
    }
    let flagged: BTreeSet<&DigestId> = bad.iter().map(|&i| &inputs.digests[i].0).collect();
    findings.extend(mirror(inputs, &tree, &flagged));
    findings
}

fn mismatch(id: &DigestId, expected: Hash, actual: Hash) -> TamperFinding {
    TamperFinding::DigestMismatch {
        digest_id: id.clone(),
        expected_root: expected,
        actual_root: actual,
    }
}

/// The leaves recomputed from the first row at each seq, for the unbroken run
/// of seqs starting at zero.
fn recomputed_leaves(revisions: &[RevisionRecord]) -> Vec<Hash> {
    let mut by_seq: BTreeMap<u64, Hash> = BTreeMap::new();
    for r in revisions {
        by_seq
            .entry(r.seq.0)
            .or_insert_with(|| leaf_hash(&r.canonical_bytes));
    }
    by_seq
        .into_iter()
        .enumerate()
        .take_while(|(expected, (seq, _))| u64::try_from(*expected) == Ok(*seq))
        .map(|(_, (_, leaf))| leaf)
        .collect()
}

/// The root over the first `s` leaves for every `s` in `sizes` that the leaves
/// reach, built in one pass over the leaves.
pub fn roots_at(leaves: &[Hash], sizes: &BTreeSet<u64>) -> BTreeMap<u64, Hash> {
    let mut frontier = Frontier::empty();
    let mut rest = leaves.iter();
    let mut out = BTreeMap::new();
    for &size in sizes {
        while frontier.size() < size {
            let Some(leaf) = rest.next() else { return out };
            if frontier.push(*leaf).is_err() {
                return out;
            }
        }
        out.insert(size, frontier.root());
    }
    out
}

/// Each digest must be consistent with the next one by `tree_size`. A failure
/// marks the later digest, once. Two digests both rebuilt from the same rows
/// are consistent by construction, so no proof is built for them.
fn consistency(
    inputs: &VerificationInputs,
    tree: &MerkleTree,
    order: &[usize],
    rebuilt: &BTreeMap<usize, Hash>,
    bad: &mut BTreeSet<usize>,
    findings: &mut Vec<TamperFinding>,
) {
    for pair in order.windows(2) {
        if rebuilt.contains_key(&pair[0]) && rebuilt.contains_key(&pair[1]) {
            continue;
        }
        let (a, b) = (&inputs.digests[pair[0]].1, &inputs.digests[pair[1]]);
        let Ok(proof) = tree.consistency_proof(a.tree_size, b.1.tree_size) else {
            continue;
        };
        if verify_consistency(&a.root, &b.1.root, &proof) || !bad.insert(pair[1]) {
            continue;
        }
        let expected = tree.root_at(b.1.tree_size).unwrap_or(b.1.root);
        findings.push(mismatch(&b.0, expected, b.1.root));
    }
}

/// V-GAP.4: when digest `i` is the first to differ and no revision finding
/// explains it, name the lowest seq that `i` alone covers.
fn localise(
    inputs: &VerificationInputs,
    tree: &MerkleTree,
    order: &[usize],
    rebuilt: &BTreeMap<usize, Hash>,
    first_bad: usize,
    revision_findings: &[TamperFinding],
) -> Option<TamperFinding> {
    let size_i = inputs.digests[first_bad].1.tree_size;
    // Rows ending before this digest is truncation, not an insertion: no label.
    if (stored_rows(inputs) as u64) < size_i {
        return None;
    }
    // The rows rebuild the mirrored root: the stored digest changed, not the rows.
    let rows_root = tree.root_at(size_i).ok();
    if inputs
        .mirror
        .iter()
        .any(|e| e.tree_size == size_i && Some(e.root) == rows_root)
    {
        return None;
    }
    let size_j = order
        .iter()
        .take_while(|&&k| k != first_bad)
        .filter(|k| rebuilt.contains_key(k))
        .map(|&k| inputs.digests[k].1.tree_size)
        .filter(|&s| s < size_i)
        .max()?;
    let explained = revision_findings
        .iter()
        .filter_map(finding_seq)
        .any(|s| (size_j..size_i).contains(&s));
    (!explained).then_some(TamperFinding::RevisionInjected {
        seq: kyrbeis_ledger::domain::journal::RevisionSeq(size_j),
    })
}

/// Rows in the journal, including those that could not be decoded.
fn stored_rows(inputs: &VerificationInputs) -> usize {
    inputs.revisions.len() + inputs.undecodable.len()
}

fn finding_seq(f: &TamperFinding) -> Option<u64> {
    match f {
        TamperFinding::RevisionAltered { seq, .. }
        | TamperFinding::RevisionMissing { seq }
        | TamperFinding::RevisionInjected { seq }
        | TamperFinding::RevisionUndecodable { seq } => Some(seq.0),
        _ => None,
    }
}

/// Mirror comparison and the tip check. A digest already reported as a
/// mismatch is not reported again.
fn mirror(
    inputs: &VerificationInputs,
    tree: &MerkleTree,
    flagged: &BTreeSet<&DigestId>,
) -> Vec<TamperFinding> {
    let mut out = Vec::new();
    for e in &inputs.mirror {
        let same: Vec<&(DigestId, Digest)> = inputs
            .digests
            .iter()
            .filter(|(_, d)| d.tree_size == e.tree_size)
            .collect();
        let Some((id, d)) = same.first() else {
            out.push(TamperFinding::DigestMissing {
                tree_size: e.tree_size,
            });
            continue;
        };
        if same.iter().any(|(_, d)| d.root == e.root) || flagged.contains(id) {
            continue;
        }
        let expected = tree.root_at(e.tree_size).unwrap_or(d.root);
        // The rows may still rebuild the mirrored root while the stored digest was
        // changed; then the stored root is the value that differs (T14.3).
        let actual = if e.root == expected { d.root } else { e.root };
        out.push(mismatch(id, expected, actual));
    }
    let stored_size = u64::try_from(stored_rows(inputs)).unwrap_or(u64::MAX);
    if let Some(mirrored_size) = inputs.mirror.iter().map(|e| e.tree_size).max()
        && stored_size < mirrored_size
    {
        out.push(TamperFinding::TipRegressed {
            mirrored_size,
            stored_size,
        });
    }
    out
}
