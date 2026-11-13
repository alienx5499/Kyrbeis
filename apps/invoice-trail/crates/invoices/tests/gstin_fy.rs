//! Financial_Year, InvoiceDate and InvoiceNumber rules, and the GSTIN properties
//! (requirements I7.3, I4.4). Second half of `gstin`; GSTINs are obviously fake.
use invoices::domain::error::DomainError;
use invoices::domain::fy::{FinancialYear, InvoiceDate};
use invoices::domain::gstin::Gstin;
use invoices::domain::number::InvoiceNumber;
use proptest::prelude::*;
fn fy_of(date: &str) -> u16 {
    InvoiceDate::parse(date)
        .unwrap()
        .financial_year()
        .start_year()
}

// ---- InvoiceDate and Financial_Year (I4.4) ----

#[test]
fn financial_year_runs_april_to_march_named_by_starting_year() {
    assert_eq!(fy_of("2025-04-01"), 2025);
    assert_eq!(fy_of("2025-12-31"), 2025);
    assert_eq!(fy_of("2026-01-01"), 2025);
    assert_eq!(fy_of("2026-03-31"), 2025);
    assert_eq!(fy_of("2026-04-01"), 2026);
    assert_eq!(fy_of("2025-03-31"), 2024);
}

#[test]
fn financial_year_prints_start_year_without_padding() {
    let fy: FinancialYear = InvoiceDate::parse("2026-02-10").unwrap().financial_year();
    assert_eq!(fy.to_string(), "2025");
}

#[test]
fn date_parses_only_strict_yyyy_mm_dd() {
    assert_eq!(
        InvoiceDate::parse("2025-04-01").unwrap().as_str(),
        "2025-04-01"
    );
    for bad in [
        "",
        "2025-4-1",
        "25-04-01",
        "2025/04/01",
        "2025-04-01 ",
        " 2025-04-01",
        "01-04-2025",
        "20250401",
        "2025-04-01T00:00:00Z",
        "2025-00-10",
        "2025-13-01",
        "2025-04-00",
        "2025-04-31",
        "2025-06-31",
        "2025-02-29",
        "2100-02-29",
        "2025-0a-01",
        "2025-04-+1",
        "\u{0662}025-04-01",
    ] {
        assert_eq!(
            InvoiceDate::parse(bad),
            Err(DomainError::BadDate),
            "{bad:?}"
        );
    }
}

#[test]
fn date_accepts_leap_days_and_month_ends() {
    for ok in [
        "2024-02-29",
        "2000-02-29",
        "2025-02-28",
        "2025-01-31",
        "2025-04-30",
        "2025-12-31",
    ] {
        assert_eq!(InvoiceDate::parse(ok).unwrap().as_str(), ok);
    }
}

#[test]
fn same_number_in_next_financial_year_is_a_different_year_with_a_valid_number() {
    // I4.4: the number itself is valid in both years; only the Financial_Year differs.
    let n = InvoiceNumber::parse("INV/001").unwrap();
    let last_day = InvoiceDate::parse("2026-03-31").unwrap().financial_year();
    let first_day = InvoiceDate::parse("2026-04-01").unwrap().financial_year();
    assert_ne!(last_day, first_day);
    assert_eq!(n.as_str(), "INV/001");
}

// ---- InvoiceNumber ----

#[test]
fn number_accepts_one_to_sixteen_allowed_characters() {
    for ok in [
        "1",
        "A",
        "z",
        "INV-001",
        "2025/26/0042",
        "a/B-c/9",
        "ABCDEFGH12345678",
        "-",
        "/",
    ] {
        assert_eq!(InvoiceNumber::parse(ok).unwrap().as_str(), ok);
    }
}

#[test]
fn number_rejects_empty_too_long_and_foreign_characters() {
    for bad in [
        "",
        "ABCDEFGH123456789",
        "INV 001",
        "INV_001",
        "INV|001",
        "INV.001",
        "INV\\001",
        "INV#1",
        "INV\n1",
        " INV1",
        "INV1 ",
        "\u{00C9}",
        "\u{0663}",
        "INV\u{2013}1",
    ] {
        assert_eq!(
            InvoiceNumber::parse(bad),
            Err(DomainError::BadInvoiceNumber),
            "{bad:?}"
        );
    }
}

#[test]
fn number_length_limit_counts_characters_not_bytes() {
    // 16 allowed characters pass; one more fails; a 2-byte character fails on its own.
    assert!(InvoiceNumber::parse(&"a".repeat(16)).is_ok());
    assert_eq!(
        InvoiceNumber::parse(&"a".repeat(17)),
        Err(DomainError::BadInvoiceNumber)
    );
    assert_eq!(
        InvoiceNumber::parse(&format!("{}\u{00E9}", "a".repeat(15))),
        Err(DomainError::BadInvoiceNumber)
    );
}

// ---- properties (256 cases) ----

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // proves I4
    #[test]
    fn financial_year_start_is_year_from_april_else_previous(
        year in 2000u16..2100, month in 1u8..=12, day in 1u8..=28,
    ) {
        let text = format!("{year:04}-{month:02}-{day:02}");
        let date = InvoiceDate::parse(&text).unwrap();
        prop_assert_eq!(date.as_str(), text);
        let expected = if month >= 4 { year } else { year - 1 };
        prop_assert_eq!(date.financial_year().start_year(), expected);
        prop_assert_eq!(date.financial_year().to_string(), expected.to_string());
    }

    // proves I4
    #[test]
    fn number_in_charset_and_length_is_accepted(s in "[A-Za-z0-9/-]{1,16}") {
        let n = InvoiceNumber::parse(&s).unwrap();
        prop_assert_eq!(n.as_str(), s.as_str());
    }

    // proves I4
    #[test]
    fn number_with_one_foreign_character_is_rejected(
        head in "[A-Za-z0-9/-]{0,7}",
        bad in "[^A-Za-z0-9/-]",
        tail in "[A-Za-z0-9/-]{0,7}",
    ) {
        let s = format!("{head}{bad}{tail}");
        prop_assert_eq!(InvoiceNumber::parse(&s), Err(DomainError::BadInvoiceNumber));
    }

    // proves I4
    #[test]
    fn number_longer_than_sixteen_is_rejected(s in "[A-Za-z0-9/-]{17,40}") {
        prop_assert_eq!(InvoiceNumber::parse(&s), Err(DomainError::BadInvoiceNumber));
    }

    // proves I7
    #[test]
    fn generated_well_formed_fake_gstin_round_trips(
        state in prop::sample::select(vec!["01", "07", "27", "29", "33", "38", "97", "99"]),
        pan_letters in "[A-Z]{5}",
        pan_digits in "[0-9]{4}",
        pan_check in "[A-Z]",
        entity in "[1-9A-Z]",
        last in "[0-9A-Z]",
    ) {
        let text = format!("{state}{pan_letters}{pan_digits}{pan_check}{entity}Z{last}");
        let g = Gstin::parse(&text).unwrap();
        prop_assert_eq!(g.as_str(), text.as_str());
        prop_assert_eq!(g.state_code().as_str(), state);
    }

    // proves I7
    #[test]
    fn gstin_of_wrong_length_is_rejected(s in "[0-9A-Z]{0,14}|[0-9A-Z]{16,30}") {
        prop_assert_eq!(Gstin::parse(&s), Err(DomainError::BadGstin));
    }
}
