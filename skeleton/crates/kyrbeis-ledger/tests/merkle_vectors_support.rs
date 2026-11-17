// Readers and builders for the merkle section of vectors.json, shared by merkle_vectors.rs.
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{ConsistencyProof, Hash, InclusionProof, MerkleTree};
use serde_json::Value;

pub(crate) const VECTORS: &str = include_str!("../../../vectors/vectors.json");

/// The `merkle` object of vectors.json (decision X5).
pub(crate) fn section() -> Value {
    let all: Value = serde_json::from_str(VECTORS).expect("vectors.json is not valid JSON");
    field(&all, "merkle").clone()
}

pub(crate) fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or_else(|| panic!("missing {key:?}"))
}

pub(crate) fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    field(v, key).as_array().expect("expected an array")
}

pub(crate) fn num(v: &Value, key: &str) -> u64 {
    field(v, key).as_u64().expect("expected an integer")
}

pub(crate) fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    field(v, key).as_str().expect("expected a string")
}

pub(crate) fn keys(v: &Value) -> Vec<&str> {
    let object = v.as_object().expect("expected an object");
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

/// Exactly 64 lowercase hex characters, checked before decoding.
pub(crate) fn hash_of(s: &str) -> Hash {
    let ok = s.len() == 64 && s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    assert!(ok, "not 64 lowercase hex characters: {s:?}");
    hex::decode(s).unwrap().try_into().unwrap()
}

pub(crate) fn hash(v: &Value, key: &str) -> Hash {
    hash_of(text(v, key))
}

pub(crate) fn path(v: &Value) -> Vec<Hash> {
    let items = list(v, "path").iter();
    items.map(|h| hash_of(h.as_str().unwrap())).collect()
}

pub(crate) fn entry<'a>(s: &'a Value, name: &str, want: &[(&str, u64)]) -> &'a Value {
    let mut all = list(s, name).iter();
    all.find(|e| want.iter().all(|(k, n)| num(e, k) == *n))
        .unwrap_or_else(|| panic!("no entry in {name} with {want:?}"))
}

pub(crate) fn incl_entry(s: &Value, i: u64, n: u64) -> &Value {
    let want = [("leaf_index", i), ("tree_size", n)];
    entry(s, "inclusion_proofs", &want)
}

pub(crate) fn cons_entry(s: &Value, o: u64, n: u64) -> &Value {
    entry(s, "consistency_proofs", &[("old_size", o), ("new_size", n)])
}

// Proofs are built from file data only, never from MerkleTree.
pub(crate) fn inclusion(p: &Value) -> InclusionProof {
    InclusionProof {
        leaf_index: num(p, "leaf_index"),
        tree_size: num(p, "tree_size"),
        path: path(p),
    }
}

pub(crate) fn consistency(p: &Value) -> ConsistencyProof {
    ConsistencyProof {
        old_size: num(p, "old_size"),
        new_size: num(p, "new_size"),
        path: path(p),
    }
}

/// The seven Test_Leaves rebuilt from their input strings with `leaf_hash`.
pub(crate) fn rebuilt(s: &Value) -> Vec<Hash> {
    let it = list(s, "leaves").iter();
    it.map(|l| leaf_hash(text(l, "input").as_bytes())).collect()
}

// The same three values as computed by the Rust tree, panicking on an error.
pub(crate) fn tree_root(t: &MerkleTree, n: u64) -> Hash {
    t.root_at(n)
        .unwrap_or_else(|e| panic!("root at size {n}: {e:?}"))
}

pub(crate) fn tree_incl(t: &MerkleTree, i: u64, n: u64) -> InclusionProof {
    let r = t.inclusion_proof(i, n);
    r.unwrap_or_else(|e| panic!("inclusion {i} at {n}: {e:?}"))
}

pub(crate) fn tree_cons(t: &MerkleTree, o: u64, n: u64) -> ConsistencyProof {
    let r = t.consistency_proof(o, n);
    r.unwrap_or_else(|e| panic!("consistency {o} to {n}: {e:?}"))
}

pub(crate) fn same_hash(name: &str, got: &Hash, want: &Hash) {
    assert_eq!(hex::encode(got), hex::encode(want), "{name}");
}

pub(crate) fn same_path(name: &str, got: &[Hash], want: &[Hash]) {
    assert_eq!(got.len(), want.len(), "{name}: path length");
    for (k, (g, w)) in got.iter().zip(want).enumerate() {
        same_hash(&format!("{name}: path hash {k}"), g, w);
    }
}
