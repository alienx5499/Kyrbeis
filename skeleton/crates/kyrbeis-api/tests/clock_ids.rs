// proves API-2.4: the production clock writes RFC 3339 UTC text and the
// production id generator writes fresh UUIDs.
use kyrbeis_anchoring::domain::time::rfc3339_from_epoch;
use kyrbeis_api::clock::SystemClock;
use kyrbeis_api::ids::UuidIds;
use kyrbeis_ledger::{Clock, IdGenerator};
use std::collections::BTreeSet;

#[test]
fn epoch_converts_to_known_dates() {
    assert_eq!(rfc3339_from_epoch(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339_from_epoch(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(rfc3339_from_epoch(1_709_164_800), "2024-02-29T00:00:00Z");
    assert_eq!(
        rfc3339_from_epoch(1_767_225_600 + 3_661),
        "2026-01-01T01:01:01Z"
    );
    assert_eq!(rfc3339_from_epoch(1_798_761_599), "2026-12-31T23:59:59Z");
}

#[test]
fn system_clock_text_has_the_expected_shape() {
    let now = SystemClock.now();
    assert_eq!(now.len(), 20);
    let b = now.as_bytes();
    assert_eq!(
        (b[4], b[7], b[10], b[13], b[16], b[19]),
        (b'-', b'-', b'T', b':', b':', b'Z')
    );
    assert!(now.starts_with("20"));
}

#[test]
fn uuid_ids_are_unique_and_well_formed() {
    let ids = UuidIds;
    let mut seen = BTreeSet::new();
    for _ in 0..50 {
        let l = ids.ledger_id();
        let d = ids.digest_id();
        for s in [l.as_str(), d.as_str()] {
            assert_eq!(s.len(), 36);
            assert_eq!(s, s.to_lowercase());
            assert!(uuid::Uuid::parse_str(s).is_ok());
            assert!(seen.insert(s.to_string()));
        }
    }
}
