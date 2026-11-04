// Checks the `merkle` section of vectors.json against the Merkle module.
// The section is written by independent Node code; this file only reads it.
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{
    ConsistencyProof, Hash, InclusionProof, MerkleTree, verify_consistency, verify_inclusion,
};
use serde_json::Value;

const VECTORS: &str = include_str!("../../../vectors/vectors.json");

/// The `merkle` object of vectors.json (decision X5).
fn section() -> Value {
    let all: Value = serde_json::from_str(VECTORS).expect("vectors.json is not valid JSON");
    field(&all, "merkle").clone()
}

fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or_else(|| panic!("missing {key:?}"))
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    field(v, key).as_array().expect("expected an array")
}

fn num(v: &Value, key: &str) -> u64 {
    field(v, key).as_u64().expect("expected an integer")
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    field(v, key).as_str().expect("expected a string")
}

fn keys(v: &Value) -> Vec<&str> {
    let object = v.as_object().expect("expected an object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// Exactly 64 lowercase hex characters, checked before decoding.
fn hash_of(s: &str) -> Hash {
    let ok = s.len() == 64 && s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    assert!(ok, "not 64 lowercase hex characters: {s:?}");
    hex::decode(s).unwrap().try_into().unwrap()
}

fn hash(v: &Value, key: &str) -> Hash {
    hash_of(text(v, key))
}

fn path(v: &Value) -> Vec<Hash> {
    let items = list(v, "path").iter();
    items.map(|h| hash_of(h.as_str().unwrap())).collect()
}

fn entry<'a>(s: &'a Value, name: &str, want: &[(&str, u64)]) -> &'a Value {
    let mut all = list(s, name).iter();
    all.find(|e| want.iter().all(|(k, n)| num(e, k) == *n))
        .unwrap_or_else(|| panic!("no entry in {name} with {want:?}"))
}

fn incl_entry(s: &Value, i: u64, n: u64) -> &Value {
    let want = [("leaf_index", i), ("tree_size", n)];
    entry(s, "inclusion_proofs", &want)
}

fn cons_entry(s: &Value, o: u64, n: u64) -> &Value {
    entry(s, "consistency_proofs", &[("old_size", o), ("new_size", n)])
}

// Proofs are built from file data only, never from MerkleTree.
fn inclusion(p: &Value) -> InclusionProof {
    InclusionProof {
        leaf_index: num(p, "leaf_index"),
        tree_size: num(p, "tree_size"),
        path: path(p),
    }
}

fn consistency(p: &Value) -> ConsistencyProof {
    ConsistencyProof {
        old_size: num(p, "old_size"),
        new_size: num(p, "new_size"),
        path: path(p),
    }
}

/// The seven Test_Leaves rebuilt from their input strings with `leaf_hash`.
fn rebuilt(s: &Value) -> Vec<Hash> {
    let it = list(s, "leaves").iter();
    it.map(|l| leaf_hash(text(l, "input").as_bytes())).collect()
}

// The same three values as computed by the Rust tree, panicking on an error.
fn tree_root(t: &MerkleTree, n: u64) -> Hash {
    t.root_at(n)
        .unwrap_or_else(|e| panic!("root at size {n}: {e:?}"))
}

fn tree_incl(t: &MerkleTree, i: u64, n: u64) -> InclusionProof {
    let r = t.inclusion_proof(i, n);
    r.unwrap_or_else(|e| panic!("inclusion {i} at {n}: {e:?}"))
}

fn tree_cons(t: &MerkleTree, o: u64, n: u64) -> ConsistencyProof {
    let r = t.consistency_proof(o, n);
    r.unwrap_or_else(|e| panic!("consistency {o} to {n}: {e:?}"))
}

fn same_hash(name: &str, got: &Hash, want: &Hash) {
    assert_eq!(hex::encode(got), hex::encode(want), "{name}");
}

fn same_path(name: &str, got: &[Hash], want: &[Hash]) {
    assert_eq!(got.len(), want.len(), "{name}: path length");
    for (k, (g, w)) in got.iter().zip(want).enumerate() {
        same_hash(&format!("{name}: path hash {k}"), g, w);
    }
}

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
