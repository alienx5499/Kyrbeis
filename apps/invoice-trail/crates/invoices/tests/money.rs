//! Money tests (I6.2 to I6.4, I6.6 to I6.8).
//!
//! API these tests fix for task 2.2:
//! - `invoices::domain::money::Paisa(pub i64)`: derives `Debug, Clone, Copy, PartialEq, Eq`.
//! - `Paisa::parse_rupees(&str) -> Result<Paisa, DomainError>`: accepts
//!   `-?(0|[1-9]\d*)(\.\d{1,2})?`; the result is `Paisa(rupees * 100 + fraction)`
//!   where a one-digit fraction means tens of paise ("1.5" is 150).
//! - `Paisa::to_rupees_string(&self) -> String`: always two decimals ("12.00", "-0.05").
//! - `invoices::domain::error::DomainError` (derives `Debug, PartialEq, Eq`) with
//!   - `TooManyDecimals`: three or more decimal places (I6.3).
//!   - `AmountOutOfRange`: absolute value of 2^53 paisa or more, including values
//!     too large for `i64` (I6.4). It must not overflow or panic.
//!   - `MalformedAmount`: text that does not match the grammar above (I6.2).
//! - Limit: `|paisa| < 2^53` is accepted; `2^53` and above is rejected, either sign.
//!
//! Counterexample seeds are kept in `tests/regressions/money.txt`.
use crate::support::scan::{files_under, read, rel, repo_root};
use invoices::domain::error::DomainError;
use invoices::domain::money::Paisa;
use invoices::domain::tax::div_round_half_up;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::path::Path;

const LIMIT: i64 = 1 << 53;

fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/money.txt",
        ))),
        ..ProptestConfig::with_cases(256)
    }
}

#[test]
fn amount_above_2_pow_53_rejected() {
    assert_eq!(
        Paisa::parse_rupees("90071992547409.92"),
        Err(DomainError::AmountOutOfRange)
    );
    assert_eq!(
        Paisa::parse_rupees("-90071992547409.92"),
        Err(DomainError::AmountOutOfRange)
    );
    assert_eq!(
        Paisa::parse_rupees("99999999999999999999999.99"),
        Err(DomainError::AmountOutOfRange)
    );
    assert_eq!(
        Paisa::parse_rupees("90071992547409.91"),
        Ok(Paisa(LIMIT - 1))
    );
}

#[test]
fn three_decimal_places_rejected() {
    assert_eq!(
        Paisa::parse_rupees("1.234"),
        Err(DomainError::TooManyDecimals)
    );
    assert_eq!(
        Paisa::parse_rupees("0.001"),
        Err(DomainError::TooManyDecimals)
    );
    assert_eq!(
        Paisa::parse_rupees("-5.000"),
        Err(DomainError::TooManyDecimals)
    );
    assert_eq!(Paisa::parse_rupees("1.5"), Ok(Paisa(150)));
    assert_eq!(Paisa::parse_rupees("12"), Ok(Paisa(1200)));
}

#[test]
fn paisa_parse_rejects_malformed_forms() {
    // proves H7.1
    let forms = [
        "",
        "01",
        "00.5",
        "1.",
        ".5",
        "+1",
        "1e3",
        " 1",
        "1,000",
        "\u{20b9}1",
    ];
    for form in forms {
        assert_eq!(
            Paisa::parse_rupees(form),
            Err(DomainError::MalformedAmount),
            "form {form:?}"
        );
    }
}

#[test]
fn div_round_half_up_table() {
    // proves H7.2
    let table = [(5, 10, 1), (15, 10, 2), (14, 10, 1), (-5, 10, 0)];
    for (num, den, want) in table {
        assert_eq!(div_round_half_up(num, den), want, "({num}, {den})");
    }
}

#[test]
fn no_float_in_source() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    for file in files_under(&src) {
        if file.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        for (n, line) in read(&file).lines().enumerate() {
            if has_float_type(line) {
                hits.push(format!("{}:{}", rel(&file), n + 1));
            }
        }
    }
    assert!(hits.is_empty(), "floating-point type in: {hits:?}");
}

fn has_float_type(line: &str) -> bool {
    ["f32", "f64"].iter().any(|word| {
        line.match_indices(word).any(|(i, _)| {
            let before = line[..i].chars().next_back();
            let after = line[i + word.len()..].chars().next();
            let ident = |c: char| c.is_alphanumeric() || c == '_';
            !before.is_some_and(ident) && !after.is_some_and(ident)
        })
    })
}

#[test]
fn paisa_fixture_shared() {
    // proves T12.3: the same file feeds the TypeScript formatInr test.
    let path = repo_root().join("skeleton/fixtures/money/paisa.json");
    let cases: serde_json::Value = serde_json::from_str(&read(&path)).expect("fixture is JSON");
    let cases = cases.as_array().expect("fixture is a list");
    assert!(!cases.is_empty());
    for case in cases {
        let paisa: i64 = case["paisa"]
            .as_str()
            .expect("paisa")
            .parse()
            .expect("integer");
        let rupees = case["rupees"].as_str().expect("rupees");
        assert_eq!(Paisa(paisa).to_rupees_string(), rupees, "paisa {paisa}");
        assert_eq!(
            Paisa::parse_rupees(rupees),
            Ok(Paisa(paisa)),
            "rupees {rupees}"
        );
    }
}

fn rupee_text(paisa: i64) -> String {
    let sign = if paisa < 0 { "-" } else { "" };
    let abs = paisa.unsigned_abs();
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

proptest! {
    #![proptest_config(config())]

    // proves I6
    // Property 4: amount text round trip
    #[test]
    fn amount_text_round_trip(paisa in -(LIMIT - 1)..LIMIT) {
        let value = Paisa(paisa);
        let text = value.to_rupees_string();
        prop_assert_eq!(&text, &rupee_text(paisa));
        let parsed = Paisa::parse_rupees(&text);
        prop_assert_eq!(parsed, Ok(value));
        prop_assert_eq!(parsed.unwrap().to_rupees_string(), text);
    }

    // proves I6
    // Property 5: three or more decimals are rejected
    #[test]
    fn three_or_more_decimals_rejected(
        neg in any::<bool>(),
        rupees in 0u64..1_000_000_000,
        frac in "[0-9]{3,8}",
    ) {
        let text = format!("{}{rupees}.{frac}", if neg { "-" } else { "" });
        prop_assert_eq!(Paisa::parse_rupees(&text), Err(DomainError::TooManyDecimals));
    }

    // proves I6
    // Property 5: amounts at or above 2^53 paisa are rejected, whatever their size
    #[test]
    fn out_of_range_amounts_rejected(
        neg in any::<bool>(),
        paisa in (LIMIT as u128)..(10u128.pow(30)),
    ) {
        let text = format!("{}{}.{:02}", if neg { "-" } else { "" }, paisa / 100, paisa % 100);
        prop_assert_eq!(Paisa::parse_rupees(&text), Err(DomainError::AmountOutOfRange));
    }
}
