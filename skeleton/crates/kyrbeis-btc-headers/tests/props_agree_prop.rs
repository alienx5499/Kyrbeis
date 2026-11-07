//! Property 5: dual agreement.
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_btc_headers::agree::agree;
use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_ledger::AppError;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Failed(u8),
    Missing,
    Found(BlockHeader),
}

impl Outcome {
    fn build(self) -> Result<Option<BlockHeader>, AppError> {
        match self {
            Outcome::Failed(n) => Err(AppError::Store(format!("source {n}"))),
            Outcome::Missing => Ok(None),
            Outcome::Found(h) => Ok(Some(h)),
        }
    }
}

// Small value space so equal pairs occur often.
fn outcome() -> impl Strategy<Value = Outcome> {
    prop_oneof![
        any::<u8>().prop_map(Outcome::Failed),
        Just(Outcome::Missing),
        (0u8..3, 0u8..3).prop_map(|(m, b)| Outcome::Found(BlockHeader {
            merkle_root: [m; 32],
            block_hash: [b; 32],
        })),
    ]
}

fn expected(a: Outcome, b: Outcome) -> Result<Option<BlockHeader>, HeaderError> {
    match (a, b) {
        (Outcome::Failed(_), _) | (_, Outcome::Failed(_)) => Err(HeaderError::SourceFailed),
        (Outcome::Missing, Outcome::Missing) => Ok(None),
        (Outcome::Found(x), Outcome::Found(y)) if x == y => Ok(Some(x)),
        _ => Err(HeaderError::Disagreement),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_agree_prop.txt"
        ))),
        ..ProptestConfig::default()
    })]
    // Feature: headers-and-mirror, Property 5
    // proves HDR-5.2
    // proves HDR-5.3
    // proves HDR-5.4
    // proves HDR-5.5
    // proves HDR-5.6
    #[test]
    fn agree_matches_the_table(a in outcome(), b in outcome()) {
        prop_assert_eq!(agree(a.build(), b.build()), expected(a, b));
    }

    // Feature: headers-and-mirror, Property 5
    // proves HDR-5.5
    #[test]
    fn either_failure_gives_source_failed(a in outcome(), b in outcome()) {
        if matches!(a, Outcome::Failed(_)) || matches!(b, Outcome::Failed(_)) {
            prop_assert_eq!(agree(a.build(), b.build()), Err(HeaderError::SourceFailed));
        }
    }

    // Feature: headers-and-mirror, Property 5
    // proves HDR-5.4
    // proves HDR-5.6
    #[test]
    fn swapping_inputs_gives_the_same_variant(a in outcome(), b in outcome()) {
        prop_assert_eq!(agree(a.build(), b.build()), agree(b.build(), a.build()));
    }
}
