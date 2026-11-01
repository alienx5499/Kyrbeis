mod common;

use common::*;
use kyrbeis_hash::{
    HashError, Meta, Op, PreimageInput, canonical_preimage, empty_root, leaf_hash, node_hash,
};
use serde_json::json;

// UUID validation tests

#[test]
fn valid_lowercase_uuid_accepted() {
    let input = base_input();
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

#[test]
fn uppercase_uuid_rejected() {
    let input = PreimageInput {
        document_id: "01920000-0000-7000-8000-00000000000A".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

#[test]
fn invalid_uuid_format_rejected() {
    let input = PreimageInput {
        document_id: "not-a-uuid".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

#[test]
fn document_id_without_hyphens_rejected() {
    let input = PreimageInput {
        document_id: "01920000000070008000000000000001".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

#[test]
fn document_id_empty_rejected() {
    let input = PreimageInput {
        document_id: "".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

#[test]
fn document_id_braced_rejected() {
    let input = PreimageInput {
        document_id: "{01920000-0000-7000-8000-000000000001}".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

#[test]
fn document_id_urn_rejected() {
    let input = PreimageInput {
        document_id: "urn:uuid:01920000-0000-7000-8000-000000000001".to_string(),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::InvalidDocumentId)));
}

// Op/data validation tests

#[test]
fn delete_with_data_rejected() {
    let input = PreimageInput {
        op: Op::Delete,
        data: Some(json!({"x": 1})),
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::DataOnDelete)));
}

#[test]
fn delete_with_null_data_accepted() {
    let input = PreimageInput {
        seq: 1,
        block_height: 1,
        version: 1,
        op: Op::Delete,
        meta: Meta {
            actor: "clerk-1".to_string(),
            reason: Some("duplicate".to_string()),
            at: "2026-11-01T00:05:00Z".to_string(),
        },
        data: None,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

#[test]
fn put_without_data_rejected() {
    let input = PreimageInput {
        data: None,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::MissingDataOnPut)));
}

#[test]
fn put_with_data_accepted() {
    let input = base_input();
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

// Domain separation tests

#[test]
fn leaf_and_node_differ_on_same_64_bytes() {
    let bytes_64 = vec![0xAB; 64];
    let leaf = leaf_hash(&bytes_64);

    let mut left = [0u8; 32];
    let mut right = [0u8; 32];
    left.copy_from_slice(&bytes_64[0..32]);
    right.copy_from_slice(&bytes_64[32..64]);
    let node = node_hash(&left, &right);

    assert_ne!(leaf, node);
}

#[test]
fn empty_root_is_sha256_of_nothing() {
    let root = empty_root();
    let expected = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(hex::encode(root), expected);
}

// Top-level key order test

#[test]
fn top_level_key_order_is_utf16_sorted() {
    let top_keys = vec![
        "block_height",
        "data",
        "document_id",
        "ledger",
        "meta",
        "op",
        "seq",
        "table",
        "v",
        "version",
    ];
    let mut sorted = top_keys.clone();
    sorted.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    assert_eq!(top_keys, sorted);

    let meta_keys = vec!["actor", "at", "reason"];
    let mut sorted_meta = meta_keys.clone();
    sorted_meta.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    assert_eq!(meta_keys, sorted_meta);
}
