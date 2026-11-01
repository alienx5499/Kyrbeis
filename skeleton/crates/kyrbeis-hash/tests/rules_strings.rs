mod common;

use common::*;
use kyrbeis_hash::{HashError, Meta, PreimageInput, canonical_preimage};
use serde_json::json;

// NFC normalization tests

#[test]
fn duplicate_keys_after_normalization_rejected() {
    let input = with_data(json!({
        "café": 1,
        "cafe\u{0301}": 2
    }));
    let result = canonical_preimage(&input);
    assert!(matches!(
        result,
        Err(HashError::DuplicateKeyAfterNormalization)
    ));
}

#[test]
fn duplicate_keys_e_acute_forms_rejected() {
    let input = with_data(json!({
        "é": 1,
        "e\u{0301}": 2
    }));
    let result = canonical_preimage(&input);
    assert!(matches!(
        result,
        Err(HashError::DuplicateKeyAfterNormalization)
    ));
}

#[test]
fn nested_duplicate_after_nfc_rejected() {
    let input = with_data(json!({"x": {
        "é": 1,
        "e\u{0301}": 2
    }}));
    let result = canonical_preimage(&input);
    assert!(matches!(
        result,
        Err(HashError::DuplicateKeyAfterNormalization)
    ));
}

#[test]
fn nfc_applies_to_meta_and_strings() {
    let input = PreimageInput {
        meta: Meta {
            actor: "cafe\u{0301}".to_string(),
            reason: None,
            at: "2026-11-01T00:00:00Z".to_string(),
        },
        ..base_input()
    };
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains("\"café\""));
    assert!(!canonical.contains("cafe\u{0301}"));
}

// String escape tests

#[test]
fn control_char_u001f_escaped_lowercase() {
    let input = with_data(json!({"text": "\u{001f}"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(
        canonical.contains(r"\u001f"),
        "Expected \\u001f in: {}",
        canonical
    );
}

#[test]
fn tab_newline_cr_escaped() {
    let input = with_data(json!({"text": "\t\n\r"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains(r"\t"));
    assert!(canonical.contains(r"\n"));
    assert!(canonical.contains(r"\r"));
}

#[test]
fn backspace_formfeed_escaped() {
    let input = with_data(json!({"text": "\u{0008}\u{000C}"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains(r"\b"));
    assert!(canonical.contains(r"\f"));
}

#[test]
fn nul_escaped_lowercase() {
    let input = with_data(json!({"text": "\u{0000}"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains(r"\u0000"));
}

#[test]
fn quote_and_backslash_escaped() {
    let input = with_data(json!({"text": "\"\\"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains(r#"\""#));
    assert!(canonical.contains(r"\\"));
}

#[test]
fn del_and_non_ascii_raw() {
    let input = with_data(json!({"text": "\u{007F}é😀"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains("\u{007F}"));
    assert!(canonical.contains("é"));
    assert!(canonical.contains("😀"));
}

#[test]
fn forward_slash_not_escaped() {
    let input = with_data(json!({"path": "a/b"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains("\"a/b\""));
    assert!(!canonical.contains(r"\/"));
}

#[test]
fn devanagari_not_escaped() {
    let input = with_data(json!({"greeting": "नमस्ते"}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains("नमस्ते"));
}

// UTF-16 key sorting tests

#[test]
fn utf16_emoji_sorts_before_private_use() {
    let input = with_data(json!({
        "\u{E000}": "private",
        "😀": "emoji"
    }));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    let emoji_pos = canonical.find("\"😀\"").unwrap();
    let private_pos = canonical.find("\"\u{E000}\"").unwrap();
    assert!(
        emoji_pos < private_pos,
        "Emoji U+1F600 should sort before U+E000"
    );
}

#[test]
fn utf16_order_differs_from_byte_order() {
    let input = with_data(json!({
        "\u{E000}": 1,
        "😀": 2,
        "a": 3,
        "Z": 4
    }));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();

    let z_pos = canonical.find("\"Z\"").unwrap();
    let a_pos = canonical.find("\"a\"").unwrap();
    let emoji_pos = canonical.find("\"😀\"").unwrap();
    let private_pos = canonical.find("\"\u{E000}\"").unwrap();

    assert!(z_pos < a_pos);
    assert!(a_pos < emoji_pos);
    assert!(emoji_pos < private_pos);

    let expected_substring = "\"Z\":4,\"a\":3,\"😀\":2,\"\u{E000}\":1";
    assert!(
        canonical.contains(expected_substring),
        "Expected substring not found.\nCanonical: {}\nExpected substring: {}",
        canonical,
        expected_substring
    );
}

#[test]
fn key_order_reader_sees_written_order() {
    let objects = object_keys_in_order(r#"{"b":1,"a":{"d":"x,\"y\":","c":2}}"#);
    assert_eq!(objects, vec![vec!["d", "c"], vec!["b", "a"]]);
    assert!(!strictly_utf16_sorted(&objects[0]));
}
