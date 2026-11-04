// Deterministic sweeps for the Merkle module: plain tests, no proptest. Properties 3 and 5
// are swept over every size and pair up to 300. Properties 4 and 6 are exhaustive here only
// up to size 64 and sampled by proptest up to 300: the full range would cost O(n^3) proofs
// and rebuilds.
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{Hash, MerkleTree, verify_consistency, verify_inclusion};

// Deterministic leaves for the sweeps: leaf i is the hash of the text "leaf-i".
fn sweep_leaves() -> Vec<Hash> {
    (0..300)
        .map(|i| leaf_hash(format!("leaf-{i}").as_bytes()))
        .collect()
}

// Property 3 over ALL sizes 1..=300 and ALL indices, with one 300-leaf tree.
// proves MRK-2
#[test]
fn every_size_1_to_300_has_valid_inclusion_proofs_for_every_index() {
    let leaves = sweep_leaves();
    let tree = MerkleTree::from_leaves(leaves.clone());
    for size in 1..=300u64 {
        let root = tree.root_at(size).unwrap();
        let max_len = usize::try_from(u64::BITS - (size - 1).leading_zeros()).unwrap();
        for (i, leaf) in leaves
            .iter()
            .enumerate()
            .take(usize::try_from(size).unwrap())
        {
            let index = u64::try_from(i).unwrap();
            let proof = tree.inclusion_proof(index, size).unwrap();
            assert_eq!((proof.leaf_index, proof.tree_size), (index, size), "fields");
            assert!(
                proof.path.len() <= max_len,
                "path length, index {index} size {size}"
            );
            assert!(
                verify_inclusion(leaf, &proof, &root),
                "index {index} size {size}"
            );
        }
    }
}

// Property 5 over ALL pairs 1 <= old <= new <= 300, with one 300-leaf tree.
// proves MRK-2
#[test]
fn every_pair_of_sizes_up_to_300_has_a_valid_consistency_proof() {
    let tree = MerkleTree::from_leaves(sweep_leaves());
    for new_size in 1..=300u64 {
        let new_root = tree.root_at(new_size).unwrap();
        for old_size in 1..=new_size {
            let old_root = tree.root_at(old_size).unwrap();
            let proof = tree.consistency_proof(old_size, new_size).unwrap();
            assert_eq!(
                (proof.old_size, proof.new_size),
                (old_size, new_size),
                "fields"
            );
            assert_eq!(
                proof.path.is_empty(),
                old_size == new_size,
                "{old_size},{new_size}"
            );
            assert!(
                verify_consistency(&old_root, &new_root, &proof),
                "{old_size},{new_size}"
            );
        }
    }
}

fn named(n: usize) -> Vec<Hash> {
    (0..n)
        .map(|i| leaf_hash(format!("leaf-{i}").as_bytes()))
        .collect()
}

fn at(i: u64) -> usize {
    usize::try_from(i).unwrap()
}

// Property 4 over ALL sizes 2..=64 and ALL index pairs i != j (all leaf hashes differ).
// proves MRK-2
#[test]
fn no_other_leaf_verifies_for_any_index_pair_up_to_64() {
    let leaves = named(64);
    let tree = MerkleTree::from_leaves(leaves.clone());
    for size in 2..=64u64 {
        let root = tree.root_at(size).unwrap();
        for i in 0..size {
            let proof = tree.inclusion_proof(i, size).unwrap();
            assert!(
                verify_inclusion(&leaves[at(i)], &proof, &root),
                "control {i} of {size}"
            );
            for j in (0..size).filter(|&j| j != i) {
                let ok = verify_inclusion(&leaves[at(j)], &proof, &root);
                assert!(
                    !ok,
                    "leaf {j} verified with the proof of {i} at size {size}"
                );
            }
        }
    }
}

// Property 6 over ALL pairs 1 <= old <= new <= 64 and EVERY leaf index below old.
// proves MRK-2
#[test]
fn a_changed_old_journal_never_verifies_for_all_pairs_up_to_64() {
    let leaves = named(64);
    let tree = MerkleTree::from_leaves(leaves.clone());
    for new in 1..=64u64 {
        let new_root = tree.root_at(new).unwrap();
        for old in 1..=new {
            let old_root = tree.root_at(old).unwrap();
            let proof = tree.consistency_proof(old, new).unwrap();
            assert!(
                verify_consistency(&old_root, &new_root, &proof),
                "control ({old}, {new})"
            );
            for i in 0..at(old) {
                let (mut prefix, bit) = (leaves[..at(old)].to_vec(), i * 5 % 256);
                prefix[i][bit / 8] ^= 1 << (bit % 8);
                let changed = MerkleTree::from_leaves(prefix).root_at(old).unwrap();
                let ok = verify_consistency(&changed, &new_root, &proof);
                assert!(!ok, "leaf {i} changed, verified at ({old}, {new})");
            }
        }
    }
}
