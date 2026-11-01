use kyrbeis_hash::{
    HashError, PreimageInput, canonical_preimage, empty_root, leaf_hash, node_hash,
};
use std::fs;

#[derive(serde::Deserialize)]
struct Vectors {
    leaf_tests: Vec<LeafTest>,
    node_test: NodeTest,
    empty_root: String,
    reject_tests: Vec<RejectTest>,
}

#[derive(serde::Deserialize)]
struct LeafTest {
    name: String,
    preimage: PreimageInput,
    canonical: String,
    expected_hash: String,
}

#[derive(serde::Deserialize)]
struct NodeTest {
    left_hash: String,
    right_hash: String,
    expected_hash: String,
}

#[derive(serde::Deserialize)]
struct RejectTest {
    name: String,
    preimage: PreimageInput,
    expected_error: String,
}

fn load_vectors() -> Vectors {
    // Path relative to workspace root
    let paths = [
        "skeleton/vectors/vectors.json",
        "../../skeleton/vectors/vectors.json",
        "../../../skeleton/vectors/vectors.json",
    ];

    for path in &paths {
        if let Ok(content) = fs::read_to_string(path) {
            return serde_json::from_str(&content).unwrap();
        }
    }

    panic!("Could not find skeleton/vectors/vectors.json");
}

#[test]
fn test_leaf_vectors() {
    let vectors = load_vectors();
    for test in vectors.leaf_tests {
        let canonical = canonical_preimage(&test.preimage).unwrap();
        let canonical_str = String::from_utf8(canonical.clone()).unwrap();
        assert_eq!(
            canonical_str, test.canonical,
            "Canonical mismatch for {}",
            test.name
        );

        let hash = leaf_hash(&canonical);
        let hash_hex = hex::encode(hash);
        assert_eq!(
            hash_hex, test.expected_hash,
            "Hash mismatch for {}",
            test.name
        );
    }
}

#[test]
fn test_node_vector() {
    let vectors = load_vectors();
    let left = hex::decode(&vectors.node_test.left_hash).unwrap();
    let right = hex::decode(&vectors.node_test.right_hash).unwrap();

    let left_arr: [u8; 32] = left.try_into().unwrap();
    let right_arr: [u8; 32] = right.try_into().unwrap();

    let hash = node_hash(&left_arr, &right_arr);
    let hash_hex = hex::encode(hash);
    assert_eq!(
        hash_hex, vectors.node_test.expected_hash,
        "Node hash mismatch"
    );
}

#[test]
fn test_empty_root_vector() {
    let vectors = load_vectors();
    let hash = empty_root();
    let hash_hex = hex::encode(hash);
    assert_eq!(hash_hex, vectors.empty_root, "Empty root hash mismatch");
}

#[test]
fn test_reject_vectors() {
    let vectors = load_vectors();
    for test in vectors.reject_tests {
        let result = canonical_preimage(&test.preimage);
        assert!(result.is_err(), "Expected error for {}", test.name);

        let err = result.unwrap_err();
        let err_name = match err {
            HashError::FloatNotAllowed => "FloatNotAllowed",
            HashError::IntegerOutOfRange => "IntegerOutOfRange",
            _ => "Other",
        };
        assert_eq!(
            err_name, test.expected_error,
            "Wrong error type for {}",
            test.name
        );
    }
}
