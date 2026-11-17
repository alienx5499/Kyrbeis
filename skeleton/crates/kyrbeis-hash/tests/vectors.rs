use kyrbeis_hash::{
    HashError, PreimageInput, canonical_preimage, empty_root, leaf_hash, node_hash,
};
use std::collections::BTreeSet;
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
    /// Set on entries only one language can run (for example `"ts"`).
    only: Option<String>,
}

const RAW_PATHS: [&str; 3] = [
    "skeleton/vectors/vectors.json",
    "../../skeleton/vectors/vectors.json",
    "../../../skeleton/vectors/vectors.json",
];

fn load_raw() -> serde_json::Value {
    for path in &RAW_PATHS {
        if let Ok(content) = fs::read_to_string(path) {
            return serde_json::from_str(&content).unwrap();
        }
    }
    panic!("Could not find skeleton/vectors/vectors.json");
}

fn load_vectors() -> Vectors {
    serde_json::from_value(load_raw()).unwrap()
}

fn raw_len(key: &str) -> usize {
    load_raw()[key].as_array().unwrap().len()
}

/// Checks every leaf vector and returns how many it checked.
fn check_leaf_vectors(tests: &[LeafTest]) -> usize {
    for test in tests {
        let canonical = canonical_preimage(&test.preimage).unwrap();
        let canonical_str = String::from_utf8(canonical.clone()).unwrap();
        assert_eq!(
            canonical_str, test.canonical,
            "Canonical mismatch for {}",
            test.name
        );
        let hash_hex = hex::encode(leaf_hash(&canonical));
        assert_eq!(
            hash_hex, test.expected_hash,
            "Hash mismatch for {}",
            test.name
        );
    }
    tests.len()
}

fn error_name(err: HashError) -> &'static str {
    match err {
        HashError::FloatNotAllowed => "FloatNotAllowed",
        HashError::IntegerOutOfRange => "IntegerOutOfRange",
        HashError::InvalidDocumentId => "InvalidDocumentId",
        HashError::DataOnDelete => "DataOnDelete",
        HashError::MissingDataOnPut => "MissingDataOnPut",
        HashError::DuplicateKeyAfterNormalization => "DuplicateKeyAfterNormalization",
    }
}

/// Every code the Rust enum has; adding a variant breaks `error_name` first.
const RUST_CODES: [&str; 6] = [
    "FloatNotAllowed",
    "IntegerOutOfRange",
    "InvalidDocumentId",
    "DataOnDelete",
    "MissingDataOnPut",
    "DuplicateKeyAfterNormalization",
];

/// Runs every Rust-runnable reject vector; returns (run, skipped, codes seen).
fn check_reject_vectors(tests: &[RejectTest]) -> (usize, usize, BTreeSet<String>) {
    let (mut run, mut skipped, mut codes) = (0, 0, BTreeSet::new());
    for test in tests {
        if test.only.is_some() {
            skipped += 1;
            continue;
        }
        let err = canonical_preimage(&test.preimage)
            .expect_err(&format!("Expected error for {}", test.name));
        assert_eq!(
            error_name(err),
            test.expected_error,
            "Wrong error type for {}",
            test.name
        );
        codes.insert(test.expected_error.clone());
        run += 1;
    }
    (run, skipped, codes)
}

fn assert_codes_cover_enum(codes: &BTreeSet<String>) {
    let expected: BTreeSet<String> = RUST_CODES.iter().map(|c| c.to_string()).collect();
    assert_eq!(codes, &expected, "reject vectors must cover each HashError");
}

#[test]
fn test_leaf_vectors() {
    let vectors = load_vectors();
    let checked = check_leaf_vectors(&vectors.leaf_tests);
    assert_eq!(checked, raw_len("leaf_tests"), "leaf_tests count");
}

#[test]
fn test_node_vector() {
    let vectors = load_vectors();
    let left: [u8; 32] = hex::decode(&vectors.node_test.left_hash)
        .unwrap()
        .try_into()
        .unwrap();
    let right: [u8; 32] = hex::decode(&vectors.node_test.right_hash)
        .unwrap()
        .try_into()
        .unwrap();
    let hash_hex = hex::encode(node_hash(&left, &right));
    assert_eq!(
        hash_hex, vectors.node_test.expected_hash,
        "Node hash mismatch"
    );
}

#[test]
fn test_empty_root_vector() {
    let vectors = load_vectors();
    let hash_hex = hex::encode(empty_root());
    assert_eq!(hash_hex, vectors.empty_root, "Empty root hash mismatch");
}

#[test]
fn test_reject_vectors() {
    let vectors = load_vectors();
    let (run, skipped, codes) = check_reject_vectors(&vectors.reject_tests);
    assert_eq!(run + skipped, raw_len("reject_tests"), "reject_tests count");
    assert_codes_cover_enum(&codes);
}

// proves H10.4: a code without a vector is caught.
#[test]
fn code_without_a_reject_vector_is_detected() {
    let mut vectors = load_vectors();
    vectors
        .reject_tests
        .retain(|t| t.expected_error != "DataOnDelete");
    let (_, _, codes) = check_reject_vectors(&vectors.reject_tests);
    let result = std::panic::catch_unwind(|| assert_codes_cover_enum(&codes));
    assert!(
        result.is_err(),
        "missing DataOnDelete vector went unnoticed"
    );
}

// proves H10.5: a skipped list is caught.
#[test]
fn skipped_vectors_are_detected_by_the_count() {
    let vectors = load_vectors();
    let checked = check_leaf_vectors(&vectors.leaf_tests[1..]);
    assert_ne!(checked, raw_len("leaf_tests"));
    let (run, skipped, _) = check_reject_vectors(&vectors.reject_tests[1..]);
    assert_ne!(run + skipped, raw_len("reject_tests"));
}
