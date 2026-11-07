//! Property 2: the target decoder agrees with an independent model.

use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_btc_headers::pow::target;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Independent model: big-endian byte vector of `mant * 256^(exp-3)`, or
/// `None` when the encoding is negative, zero or does not fit 256 bits.
fn model(bits: u32) -> Option<[u8; 32]> {
    let exp = (bits >> 24) as usize;
    let sign = (bits >> 23) & 1 == 1;
    let mant = [(bits >> 16) as u8 & 0x7f, (bits >> 8) as u8, bits as u8];
    if sign || mant == [0, 0, 0] {
        return None;
    }
    let mut value: Vec<u8> = mant.to_vec();
    if exp >= 3 {
        value.extend(std::iter::repeat_n(0u8, exp - 3));
    } else {
        value.truncate(exp); // dropping low bytes is a right shift by 8*(3-exp)
    }
    let first = value.iter().position(|b| *b != 0)?; // zero value
    let sig = &value[first..];
    if sig.len() > 32 {
        return None;
    }
    let mut out = [0u8; 32];
    out[32 - sig.len()..].copy_from_slice(sig);
    Some(out)
}

fn bits_strategy() -> impl Strategy<Value = u32> {
    prop_oneof![
        any::<u32>(),
        (0u32..=40, any::<u32>()).prop_map(|(e, low)| (e << 24) | (low & 0x00ff_ffff)),
        (28u32..=36, 0u32..=0x007f_ffff).prop_map(|(e, m)| (e << 24) | m),
        (0u32..=4, 0u32..=0x0000_ffff).prop_map(|(e, m)| (e << 24) | m),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_pow_model.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // Feature: headers-and-mirror, Property 2
    // proves HDR-3.3
    // proves HDR-3.4
    #[test]
    fn target_agrees_with_byte_vector_model(bits in bits_strategy()) {
        match model(bits) {
            Some(expected) => prop_assert_eq!(target(bits), Ok(expected)),
            None => prop_assert_eq!(target(bits), Err(HeaderError::BadPow)),
        }
    }
}
