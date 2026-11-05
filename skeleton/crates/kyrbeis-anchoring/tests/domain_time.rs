//! Examples for `parse_utc` (ANC-14.3 support: stored times are epoch seconds).
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::time::parse_utc;

#[test]
fn epoch_start_is_zero() {
    assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Ok(0));
}

#[test]
fn known_instants() {
    assert_eq!(parse_utc("2000-03-01T00:00:00Z"), Ok(951_868_800));
    assert_eq!(parse_utc("2024-02-29T12:34:56Z"), Ok(1_709_210_096));
    assert_eq!(parse_utc("2038-01-19T03:14:08Z"), Ok(2_147_483_648));
}

#[test]
fn leap_day_rules() {
    assert!(parse_utc("2024-02-29T00:00:00Z").is_ok());
    assert!(parse_utc("2000-02-29T00:00:00Z").is_ok());
    assert_eq!(parse_utc("2023-02-29T00:00:00Z"), Err(AnchorError::BadTime));
    assert_eq!(parse_utc("1900-02-29T00:00:00Z"), Err(AnchorError::BadTime));
}

#[test]
fn rejects_every_other_form() {
    for bad in [
        "",
        "2024-01-01",
        "2024-01-01T00:00:00",
        "2024-01-01T00:00:00z",
        "2024-01-01 00:00:00Z",
        "2024-01-01T00:00:00+00:00",
        "2024-01-01T00:00:00.000Z",
        "2024-01-01T00:00:00Z ",
        " 2024-01-01T00:00:00Z",
        "2024-1-01T00:00:00Z",
        "2024-13-01T00:00:00Z",
        "2024-00-10T00:00:00Z",
        "2024-04-31T00:00:00Z",
        "2024-01-00T00:00:00Z",
        "2024-01-01T24:00:00Z",
        "2024-01-01T00:60:00Z",
        "2024-01-01T00:00:60Z",
        "2024-01-01T00:00:+1Z",
        "+024-01-01T00:00:00Z",
        "1969-12-31T23:59:59Z",
        "２０２４-01-01T00:00:00Z",
    ] {
        assert_eq!(parse_utc(bad), Err(AnchorError::BadTime), "{bad:?}");
    }
}
