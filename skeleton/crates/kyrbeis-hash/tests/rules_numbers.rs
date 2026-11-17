use crate::common::*;
use kyrbeis_hash::{HashError, PreimageInput, canonical_preimage};
use serde_json::json;
use std::time::Instant;

// Top-level integer range tests

#[test]
fn seq_u64_max_rejected() {
    let input = PreimageInput {
        seq: u64::MAX,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn seq_two_pow_63_rejected_no_panic() {
    let input = PreimageInput {
        seq: 9223372036854775808,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn seq_two_pow_53_rejected() {
    let input = PreimageInput {
        seq: 9007199254740992,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn seq_at_2_53_minus_1_accepted() {
    let input = PreimageInput {
        seq: 9007199254740991,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

#[test]
fn block_height_at_2_53_rejected() {
    let input = PreimageInput {
        block_height: 9007199254740992,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn version_at_2_53_rejected() {
    let input = PreimageInput {
        version: 9007199254740992,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn v_u32_max_accepted() {
    let input = PreimageInput {
        v: u32::MAX,
        ..base_input()
    };
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

// Data integer range tests

#[test]
fn data_i64_min_rejected_no_panic() {
    let input = with_data(json!({"n": -9223372036854775808i64}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn data_u64_max_rejected() {
    let input = with_data(json!({"n": 18446744073709551615u64}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn integer_at_2_53_rejected() {
    let input = with_data(json!({"n": 9007199254740992i64}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn integer_at_neg_2_53_rejected() {
    let input = with_data(json!({"n": -9007199254740992i64}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn integer_at_2_53_minus_1_accepted() {
    let input = with_data(json!({"n": 9007199254740991i64}));
    let result = canonical_preimage(&input);
    assert!(result.is_ok());
}

// proves HTS-4.2, HTS-4.3
#[test]
fn data_integer_boundary_rejects_two_pow_53_and_accepts_one_less() {
    let at_limit = with_data(json!({"n": 9007199254740992i64}));
    let below_limit = with_data(json!({"n": 9007199254740991i64}));
    assert!(matches!(
        canonical_preimage(&at_limit),
        Err(HashError::IntegerOutOfRange)
    ));
    let text = String::from_utf8(canonical_preimage(&below_limit).unwrap()).unwrap();
    assert!(text.contains("\"data\":{\"n\":9007199254740991}"));
}

#[test]
fn data_negative_max_safe_accepted() {
    let input = with_data(json!({"n": -9007199254740991i64}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    assert!(canonical.contains("-9007199254740991"));
}

#[test]
fn data_negative_two_pow_53_rejected() {
    let input = with_data(json!({"n": -9007199254740992i64}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
fn data_zero_and_negative_zero_integer() {
    let input = with_data(json!({"a": 0, "b": -0}));
    let result = canonical_preimage(&input).unwrap();
    let canonical = String::from_utf8(result).unwrap();
    let a_idx = canonical.find("\"a\":").unwrap();
    let b_idx = canonical.find("\"b\":").unwrap();
    assert!(&canonical[a_idx..].starts_with("\"a\":0"));
    assert!(&canonical[b_idx..].starts_with("\"b\":0"));
}

// Float rejection tests

#[test]
fn float_18_5_rejected() {
    let input = with_data(json!({"rate": 18.5}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::FloatNotAllowed)));
}

#[test]
fn float_1_0_rejected() {
    let input = with_data(json!({"x": 1.0}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::FloatNotAllowed)));
}

#[test]
fn nested_float_rejected() {
    let input = with_data(json!({"a": [{"b": 2.5}]}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::FloatNotAllowed)));
}

#[test]
fn nested_big_integer_rejected() {
    let input = with_data(json!({"a": [[9007199254740992i64]]}));
    let result = canonical_preimage(&input);
    assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
}

#[test]
#[ignore = "slow growth timing check (up to 16,000 keys); run by hand with -- --ignored"]
fn growth_check() {
    for n in [1_000, 4_000, 16_000] {
        let mut data = serde_json::Map::new();
        for i in 0..n {
            data.insert(format!("key_{}", i), json!(format!("value_{}", i)));
        }

        let input = with_data(json!(data));

        let mut times = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            let _ = canonical_preimage(&input).unwrap();
            times.push(start.elapsed().as_micros());
        }

        times.sort();
        let median = times[times.len() / 2];
        println!("n={}: median={}µs", n, median);
    }

    let mut deep_value = json!("leaf");
    for _ in 0..100 {
        let mut obj = serde_json::Map::new();
        obj.insert("x".to_string(), deep_value);
        deep_value = json!(obj);
    }

    let input = with_data(deep_value);

    let mut times = Vec::new();
    for _ in 0..20 {
        let start = Instant::now();
        let _ = canonical_preimage(&input).unwrap();
        times.push(start.elapsed().as_micros());
    }

    times.sort();
    let median = times[times.len() / 2];
    println!("depth=100: median={}µs", median);
}
