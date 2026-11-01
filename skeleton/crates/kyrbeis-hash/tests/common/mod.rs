#![allow(dead_code)]

use kyrbeis_hash::{Meta, Op, PreimageInput};
use proptest::prelude::*;
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

const MAX_SAFE: u64 = 9_007_199_254_740_991;

/// Base input with all required fields set to valid defaults.
pub fn base_input() -> PreimageInput {
    PreimageInput {
        v: 1,
        ledger: "demo".to_string(),
        seq: 0,
        block_height: 0,
        table: "invoices".to_string(),
        document_id: "01920000-0000-7000-8000-000000000001".to_string(),
        version: 0,
        op: Op::Put,
        meta: Meta {
            actor: "clerk-1".to_string(),
            reason: None,
            at: "2026-11-01T00:00:00Z".to_string(),
        },
        data: Some(json!({"k": "v"})),
    }
}

/// Create input with custom data field.
pub fn with_data(data: Value) -> PreimageInput {
    PreimageInput {
        data: Some(data),
        ..base_input()
    }
}

/// Convert PreimageInput to canonical string (UTF-8).
pub fn canonical_str(input: &PreimageInput) -> String {
    let bytes = kyrbeis_hash::canonical_preimage(input).unwrap();
    String::from_utf8(bytes).unwrap()
}

/// Mixed Unicode string strategy for property tests.
pub fn arb_mixed_string() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9_-]{1,20}",
        "[a-z\u{0300}-\u{036f}]{3,10}",
        "[\u{0900}-\u{097f}]{2,8}",
        "[\u{1100}-\u{1200}]{2,6}",
        "[\u{1f300}-\u{1f600}]{1,3}",
    ]
    .prop_map(|s| s.to_string())
}

/// Mixed string already in NFC, for object keys that must stay distinct.
pub fn arb_nfc_key() -> impl Strategy<Value = String> {
    arb_mixed_string().prop_map(|s| s.nfc().collect())
}

/// Safe integer strategy (-2^53 to 2^53).
pub fn arb_safe_int() -> impl Strategy<Value = i64> {
    -(MAX_SAFE as i64)..=(MAX_SAFE as i64)
}

/// Safe u64 strategy (0 to 2^53).
pub fn arb_safe_u64() -> impl Strategy<Value = u64> {
    0..=MAX_SAFE
}

/// JSON value strategy with only safe types.
pub fn arb_json_value_safe() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        arb_safe_int().prop_map(|i| json!(i)),
        arb_mixed_string().prop_map(Value::String),
    ];
    leaf.prop_recursive(3, 32, 10, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..5).prop_map(Value::Array),
            // Keys are NFC up front so two keys never collide after normalisation.
            prop::collection::btree_map(arb_nfc_key(), inner, 0..5).prop_map(|map| {
                let obj: Map<String, Value> = map.into_iter().collect();
                Value::Object(obj)
            }),
        ]
    })
}

/// Valid PreimageInput strategy for property tests.
pub fn arb_preimage_input() -> impl Strategy<Value = PreimageInput> {
    (
        1u32..10u32,
        arb_mixed_string(),
        arb_safe_u64(),
        arb_safe_u64(),
        arb_mixed_string(),
        Just("01920000-0000-7000-8000-000000000001".to_string()),
        arb_safe_u64(),
        prop::bool::ANY,
        arb_mixed_string(),
        prop::option::of(arb_mixed_string()),
        arb_mixed_string(),
        arb_json_value_safe(),
    )
        .prop_map(
            |(
                v,
                ledger,
                seq,
                block_height,
                table,
                document_id,
                version,
                is_put,
                actor,
                reason,
                at,
                data,
            )| {
                PreimageInput {
                    v,
                    ledger,
                    seq,
                    block_height,
                    table,
                    document_id,
                    version,
                    op: if is_put { Op::Put } else { Op::Delete },
                    meta: Meta { actor, reason, at },
                    data: if is_put { Some(data) } else { None },
                }
            },
        )
}

/// Wild PreimageInput strategy that can generate invalid inputs.
pub fn arb_wild_preimage_input() -> impl Strategy<Value = PreimageInput> {
    (
        any::<u32>(),
        any::<String>(),
        any::<u64>(),
        any::<u64>(),
        any::<String>(),
        any::<String>(),
        any::<u64>(),
        prop::bool::ANY,
        any::<String>(),
        prop::option::of(any::<String>()),
        any::<String>(),
        arb_wild_json_value(),
    )
        .prop_map(
            |(
                v,
                ledger,
                seq,
                block_height,
                table,
                document_id,
                version,
                is_put,
                actor,
                reason,
                at,
                data,
            )| {
                PreimageInput {
                    v,
                    ledger,
                    seq,
                    block_height,
                    table,
                    document_id,
                    version,
                    op: if is_put { Op::Put } else { Op::Delete },
                    meta: Meta { actor, reason, at },
                    data: if is_put { Some(data) } else { None },
                }
            },
        )
}

/// Wild JSON value that can include floats and large integers.
fn arb_wild_json_value() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(|i| json!(i)),
        any::<u64>().prop_map(|u| json!(u)),
        any::<f64>()
            .prop_filter("finite", |f| f.is_finite())
            .prop_map(|f| json!(f)),
        any::<String>().prop_map(Value::String),
    ];
    leaf.prop_recursive(2, 16, 8, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Value::Array),
            prop::collection::hash_map(any::<String>(), inner, 0..3).prop_map(|map| {
                let obj: Map<String, Value> = map.into_iter().collect();
                Value::Object(obj)
            }),
        ]
    })
}

/// Keys of every object in a canonical JSON string, in the order they were written.
/// Reads the bytes directly, so it sees the real output order (serde_json::Map would re-sort).
pub fn object_keys_in_order(json: &str) -> Vec<Vec<String>> {
    enum Frame {
        Object { keys: Vec<String>, expect_key: bool },
        Array,
    }
    let bytes = json.as_bytes();
    let mut stack: Vec<Frame> = Vec::new();
    let mut done = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => stack.push(Frame::Object {
                keys: Vec::new(),
                expect_key: true,
            }),
            b'[' => stack.push(Frame::Array),
            b'}' | b']' => {
                if let Some(Frame::Object { keys, .. }) = stack.pop() {
                    done.push(keys);
                }
            }
            b',' => {
                if let Some(Frame::Object { expect_key, .. }) = stack.last_mut() {
                    *expect_key = true;
                }
            }
            b':' => {
                if let Some(Frame::Object { expect_key, .. }) = stack.last_mut() {
                    *expect_key = false;
                }
            }
            b'"' => {
                let start = i;
                i += 1;
                while bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                if let Some(Frame::Object {
                    keys,
                    expect_key: true,
                }) = stack.last_mut()
                {
                    keys.push(serde_json::from_str(&json[start..=i]).unwrap());
                }
            }
            _ => {}
        }
        i += 1;
    }
    done
}

/// True when the keys are in strictly increasing UTF-16 code unit order.
pub fn strictly_utf16_sorted(keys: &[String]) -> bool {
    keys.windows(2)
        .all(|w| w[0].encode_utf16().lt(w[1].encode_utf16()))
}
