//! `rfc3339_from_epoch` and `parse_utc` are inverses (S12.1).
use kyrbeis_anchoring::domain::time::{parse_utc, rfc3339_from_epoch};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
/// 9999-12-31T23:59:59Z, the largest instant `parse_utc` accepts.
const MAX_EPOCH: u64 = 253_402_300_799;
fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_time.txt",
        ))),
        ..ProptestConfig::default()
    }
}
proptest! {
    #![proptest_config(config())]
    // proves S12
    #[test]
    fn rfc3339_round_trip(secs in 0..=MAX_EPOCH) {
        prop_assert_eq!(parse_utc(&rfc3339_from_epoch(secs)), Ok(secs));
    }
}
