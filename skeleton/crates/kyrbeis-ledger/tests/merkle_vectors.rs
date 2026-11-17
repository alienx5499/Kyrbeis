// Checks the `merkle` section of vectors.json against the Merkle module.
// The section is written by independent Node code; this file only reads it.
use crate::merkle_vectors_support::*;
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{Hash, MerkleTree, verify_consistency, verify_inclusion};

// The prefixes of MRK-7.7 to MRK-7.12, typed from the requirements (MRK-7.14).
const LEAF0: &str = "305df59f";
const ROOTS: [(u64, &str); 3] = [(2, "60a53eed"), (4, "bdd1c5ff"), (7, "0b007fb9")];
const INCL: [(u64, &[&str]); 2] = [
    (3, &["fca89f57", "60a53eed", "8eae6bd3"]),
    (6, &["985bb5d3", "bdd1c5ff"]),
];
const CONS: [(u64, &[&str]); 2] = [
    (4, &["8eae6bd3"]),
    (3, &["fca89f57", "f7683632", "60a53eed", "8eae6bd3"]),
];

fn prefix(name: &str, source: &str, got: &Hash, want: &str) {
    let msg = format!("{name} ({source}): first 8 hex characters differ");
    assert_eq!(&hex::encode(got)[..8], want, "{msg}");
}

fn prefixes(name: &str, source: &str, path: &[Hash], want: &[&str]) {
    let msg = format!("{name} ({source}): wrong number of path hashes");
    assert_eq!(path.len(), want.len(), "{msg}");
    for (k, (h, w)) in path.iter().zip(want).enumerate() {
        prefix(&format!("{name}, hash {k}"), source, h, w);
    }
}

/// Every prefix of MRK-7.7 to MRK-7.12, on values supplied by closures.
fn check_all_prefixes(
    source: &str,
    leaf0: &Hash,
    root: impl Fn(u64) -> Hash,
    inclusion_path: impl Fn(u64) -> Vec<Hash>,
    consistency_path: impl Fn(u64) -> Vec<Hash>,
) {
    prefix("leaf 0", source, leaf0, LEAF0);
    for (n, want) in ROOTS {
        prefix(&format!("root at size {n}"), source, &root(n), want);
    }
    for (i, want) in INCL {
        let name = format!("inclusion {i} at 7");
        prefixes(&name, source, &inclusion_path(i), want);
    }
    for (o, want) in CONS {
        let name = format!("consistency {o} to 7");
        prefixes(&name, source, &consistency_path(o), want);
    }
}

#[test]
fn vector_structure_has_the_counts_and_keys_of_mrk_7() {
    let s = section();
    let top = "consistency_proofs inclusion_proofs leaves roots";
    assert_eq!(keys(&s), top.split(' ').collect::<Vec<_>>());
    // Name, entry count and the exact sorted key set of every entry.
    let cons_keys = "new_root new_size old_root old_size path";
    let table = [
        ("leaves", 7, "input leaf_hash"),
        ("roots", 7, "root tree_size"),
        ("inclusion_proofs", 2, "leaf_index path root tree_size"),
        ("consistency_proofs", 2, cons_keys),
    ];
    for (name, count, want) in table {
        let want: Vec<&str> = want.split(' ').collect();
        assert_eq!(list(&s, name).len(), count, "number of entries in {name}");
        for (n, e) in list(&s, name).iter().enumerate() {
            assert_eq!(keys(e), want, "keys of entry {n} in {name}");
        }
    }
    for (n, root) in list(&s, "roots").iter().enumerate() {
        let size = num(root, "tree_size");
        assert_eq!(size, n as u64 + 1, "tree size of root entry {n}");
    }
    // The four fixed proof entries exist (these panic if one is missing).
    let _ = [(3, 7), (6, 7)].map(|(i, n)| incl_entry(&s, i, n));
    let _ = [(4, 7), (3, 7)].map(|(o, n)| cons_entry(&s, o, n));
}

#[test]
fn test_leaves_rebuilt_with_leaf_hash_equal_the_vector_hashes() {
    let s = section();
    for (n, leaf) in list(&s, "leaves").iter().enumerate() {
        let input = text(leaf, "input");
        assert_eq!(input, format!("leaf-{n}"), "Test_Leaf {n}: input");
        let got = leaf_hash(input.as_bytes());
        let name = format!("Test_Leaf {n}: leaf hash");
        same_hash(&name, &got, &hash(leaf, "leaf_hash"));
    }
}

#[test]
fn roots_for_sizes_1_to_7_equal_the_vector_roots() {
    let s = section();
    let tree = MerkleTree::from_leaves(rebuilt(&s));
    for size in 1..=7 {
        let want = hash(entry(&s, "roots", &[("tree_size", size)]), "root");
        let name = format!("root at tree size {size}");
        same_hash(&name, &tree_root(&tree, size), &want);
    }
}

#[test]
fn inclusion_paths_equal_the_vector_paths() {
    let s = section();
    let tree = MerkleTree::from_leaves(rebuilt(&s));
    for want in list(&s, "inclusion_proofs").iter().map(inclusion) {
        let (i, n) = (want.leaf_index, want.tree_size);
        let got = tree_incl(&tree, i, n);
        let carried = (got.leaf_index, got.tree_size);
        assert_eq!(carried, (i, n), "inclusion {i} at {n}: sizes carried");
        same_path(&format!("inclusion {i} at {n}"), &got.path, &want.path);
    }
}

#[test]
fn consistency_paths_equal_the_vector_paths() {
    let s = section();
    let tree = MerkleTree::from_leaves(rebuilt(&s));
    for want in list(&s, "consistency_proofs").iter().map(consistency) {
        let (o, n) = (want.old_size, want.new_size);
        let got = tree_cons(&tree, o, n);
        let carried = (got.old_size, got.new_size);
        assert_eq!(carried, (o, n), "consistency {o} to {n}: sizes carried");
        same_path(&format!("consistency {o} to {n}"), &got.path, &want.path);
    }
}

#[test]
fn fixed_prefixes_hold_in_the_vector_file() {
    let s = section();
    let leaf0 = hash(&list(&s, "leaves")[0], "leaf_hash");
    let root = |n| hash(entry(&s, "roots", &[("tree_size", n)]), "root");
    let inc = |i| path(incl_entry(&s, i, 7));
    let con = |o| path(cons_entry(&s, o, 7));
    check_all_prefixes("vectors.json", &leaf0, root, inc, con);
}

#[test]
fn fixed_prefixes_hold_in_the_values_rust_computes() {
    let leaves = rebuilt(&section());
    let tree = MerkleTree::from_leaves(leaves.clone());
    let root = |n| tree_root(&tree, n);
    let inc = |i| tree_incl(&tree, i, 7).path;
    let con = |o| tree_cons(&tree, o, 7).path;
    check_all_prefixes("rust", &leaves[0], root, inc, con);
}

#[test]
fn vector_inclusion_proofs_verify_against_their_stored_root() {
    let s = section();
    let leaves = rebuilt(&s);
    for p in list(&s, "inclusion_proofs") {
        let proof = inclusion(p);
        let (i, n) = (proof.leaf_index, proof.tree_size);
        let leaf = &leaves[usize::try_from(i).expect("leaf index fits usize")];
        let ok = verify_inclusion(leaf, &proof, &hash(p, "root"));
        assert!(ok, "vector inclusion {i} at {n} does not verify");
    }
}

#[test]
fn vector_consistency_proofs_verify_against_their_stored_roots() {
    let s = section();
    for p in list(&s, "consistency_proofs") {
        let proof = consistency(p);
        let (old_root, new_root) = (hash(p, "old_root"), hash(p, "new_root"));
        let ok = verify_consistency(&old_root, &new_root, &proof);
        let (o, n) = (proof.old_size, proof.new_size);
        assert!(ok, "vector consistency {o} to {n} does not verify");
    }
}
