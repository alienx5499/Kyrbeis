//! Receipt encoding tests (ANC-14.3, receipts part).
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::receipts::{decode_receipts, encode_receipts};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_receipts.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn receipts() -> impl Strategy<Value = Vec<Receipt>> {
    prop::collection::vec(
        ("\\PC{0,40}", prop::collection::vec(any::<u8>(), 0..200))
            .prop_map(|(calendar, bytes)| Receipt { calendar, bytes }),
        0..6,
    )
}

proptest! {
    #![proptest_config(config())]

    // proves ANC-14.3
    // Feature: anchoring, Property 12 (receipts part): Storage round trip
    #[test]
    fn receipts_round_trip(list in receipts()) {
        prop_assert_eq!(decode_receipts(&encode_receipts(&list).unwrap()), Ok(list));
    }

    // proves ANC-14.3
    // Feature: anchoring, Property 12 (receipts part): Storage round trip
    #[test]
    fn every_strict_prefix_is_rejected(list in receipts(), cut in any::<prop::sample::Index>()) {
        let bytes = encode_receipts(&list).unwrap();
        let at = cut.index(bytes.len());
        prop_assert_eq!(decode_receipts(&bytes[..at]), Err(AnchorError::BadReceipts));
    }
}

#[test]
fn empty_list_is_four_zero_bytes() {
    assert_eq!(encode_receipts(&[]), Ok(vec![0, 0, 0, 0]));
    assert_eq!(decode_receipts(&[0, 0, 0, 0]), Ok(vec![]));
}

#[test]
fn layout_is_big_endian_length_prefixed() {
    let r = Receipt {
        calendar: "ab".into(),
        bytes: vec![9, 8, 7],
    };
    assert_eq!(
        encode_receipts(&[r]),
        Ok(vec![
            0, 0, 0, 1, 0, 0, 0, 2, b'a', b'b', 0, 0, 0, 3, 9, 8, 7
        ])
    );
}

#[test]
fn decode_rejects_empty_input() {
    assert_eq!(decode_receipts(&[]), Err(AnchorError::BadReceipts));
}

#[test]
fn decode_rejects_trailing_bytes() {
    assert_eq!(
        decode_receipts(&[0, 0, 0, 0, 0]),
        Err(AnchorError::BadReceipts)
    );
}

#[test]
fn decode_rejects_count_larger_than_data() {
    assert_eq!(
        decode_receipts(&[0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]),
        Err(AnchorError::BadReceipts)
    );
    assert_eq!(
        decode_receipts(&[0xff, 0xff, 0xff, 0xff]),
        Err(AnchorError::BadReceipts)
    );
}

#[test]
fn decode_rejects_length_beyond_input() {
    assert_eq!(
        decode_receipts(&[0, 0, 0, 1, 0, 0, 0, 5, b'a']),
        Err(AnchorError::BadReceipts)
    );
}

#[test]
fn decode_rejects_invalid_utf8_url() {
    let bytes = [0, 0, 0, 1, 0, 0, 0, 1, 0xff, 0, 0, 0, 0];
    assert_eq!(decode_receipts(&bytes), Err(AnchorError::BadReceipts));
}
