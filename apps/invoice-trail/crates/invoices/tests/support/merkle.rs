//! Merkle checks for bundle tests: an inclusion verifier (RFC 9162 section 2.1.3.2) and the
//! shared vectors of `skeleton/vectors/vectors.json`, read as data only.
use invoices::app::fake_merkle::{audit_path, jcs, leaf_of, node, root};
use serde_json::Value;

/// Does `path` prove that `leaf` sits at `index` in a tree of `size` leaves with this `expected` root?
pub fn verify_inclusion(
    index: u64,
    size: u64,
    leaf: &str,
    path: &[String],
    expected: &str,
) -> bool {
    if index >= size {
        return false;
    }
    let (mut f, mut s, mut r) = (index, size - 1, leaf.to_owned());
    for p in path {
        if s == 0 {
            return false;
        }
        if f & 1 == 1 || f == s {
            r = node(p, &r);
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            r = node(&r, p);
        }
        f >>= 1;
        s >>= 1;
    }
    s == 0 && r == expected
}

fn vectors() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../skeleton/vectors/vectors.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("vectors.json")).expect("json")
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .expect("array")
        .iter()
        .map(|x| x.as_str().expect("str").to_owned())
        .collect()
}

/// The local tree helper reproduces the shared roots and inclusion paths.
pub fn assert_helper_matches_vectors() {
    let v = vectors();
    let leaves: Vec<String> = v["merkle"]["leaves"]
        .as_array()
        .expect("leaves")
        .iter()
        .map(|l| l["leaf_hash"].as_str().expect("leaf").to_owned())
        .collect();
    for r in v["merkle"]["roots"].as_array().expect("roots") {
        let n = r["tree_size"].as_u64().expect("size") as usize;
        assert_eq!(
            root(&leaves[..n]),
            r["root"].as_str().expect("root"),
            "root of size {n}"
        );
    }
    for p in v["merkle"]["inclusion_proofs"].as_array().expect("proofs") {
        let (i, n) = (
            p["leaf_index"].as_u64().expect("i") as usize,
            p["tree_size"].as_u64().expect("n") as usize,
        );
        assert_eq!(
            audit_path(i, &leaves[..n]),
            strings(&p["path"]),
            "path of leaf {i}"
        );
        assert!(verify_inclusion(
            i as u64,
            n as u64,
            &leaves[i],
            &strings(&p["path"]),
            p["root"].as_str().expect("r")
        ));
    }
    assert_eq!(root(&[]), v["empty_root"].as_str().expect("empty"));
    assert_fake_jcs_matches_leaf_tests(&v);
}

/// The fake `jcs()` reproduces every `leaf_tests` canonical form, and its leaf hash matches.
fn assert_fake_jcs_matches_leaf_tests(v: &Value) {
    let cases = v["leaf_tests"].as_array().expect("leaf_tests");
    assert!(!cases.is_empty(), "no leaf_tests in vectors.json");
    for c in cases {
        let name = c["name"].as_str().expect("name");
        assert_eq!(
            jcs(&c["preimage"]),
            c["canonical"].as_str().expect("canonical"),
            "canonical of {name}"
        );
        assert_eq!(
            leaf_of(&c["preimage"]),
            c["expected_hash"].as_str().expect("hash"),
            "leaf hash of {name}"
        );
    }
}

#[test]
fn fake_jcs_matches_leaf_tests() {
    assert_fake_jcs_matches_leaf_tests(&vectors());
}
