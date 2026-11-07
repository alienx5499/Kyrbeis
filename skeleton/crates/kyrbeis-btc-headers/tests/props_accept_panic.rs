//! Property 4: acceptance never panics.
use kyrbeis_btc_headers::accept::accept_header;
use kyrbeis_btc_headers::error::HeaderError;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn bytes_of_any_length() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        3 => prop::collection::vec(any::<u8>(), 0..300),
        2 => prop::collection::vec(any::<u8>(), 79..=81),
        2 => prop::collection::vec(any::<u8>(), 80),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_accept_panic.txt"
        ))),
        ..ProptestConfig::default()
    })]
    // Feature: headers-and-mirror, Property 4
    // proves HDR-3.1
    #[test]
    fn wrong_length_is_bad_length(
        bytes in bytes_of_any_length(),
        named in any::<[u8; 32]>(),
    ) {
        let result = accept_header(&bytes, &named);
        if bytes.len() != 80 {
            prop_assert_eq!(result, Err(HeaderError::BadLength));
        } else {
            prop_assert_ne!(result, Err(HeaderError::BadLength));
        }
    }

    // Feature: headers-and-mirror, Property 4
    // proves HDR-3.5
    #[test]
    fn never_panics_and_returns_value_or_typed_error(
        bytes in bytes_of_any_length(),
        named in any::<[u8; 32]>(),
    ) {
        // A panic fails the test; any Ok or Err is a typed outcome.
        match accept_header(&bytes, &named) {
            Ok(h) => prop_assert_eq!(bytes.len(), 80, "Ok only for 80 bytes, got {:?}", h),
            Err(e) => prop_assert!(matches!(
                e,
                HeaderError::BadLength | HeaderError::HashMismatch | HeaderError::BadPow
            )),
        }
    }
}
