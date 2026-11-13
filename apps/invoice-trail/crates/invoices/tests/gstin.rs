//! GSTIN, State_Code, InvoiceDate, Financial_Year and InvoiceNumber rules.
//!
//! Requirements I7.1 to I7.3 and I4.4 (design: "Crate layout", "Document ids").
//! Task 3.2 implements exactly the API used here:
//! ```text
//! domain::gstin::Gstin
//!   parse(&str) -> Result<Gstin, DomainError>        15 chars, standard shape, no case folding
//!   parse_optional(Option<&str>) -> Result<Option<Gstin>, DomainError>
//!                                                    None -> Ok(None); Some(s) -> parse(s)
//!   as_str() -> &str                                 the 15 uppercase characters
//!   state_code() -> StateCode                        the first two digits
//! domain::gstin::StateCode
//!   parse(&str) -> Result<StateCode, DomainError>    two digits: 01..=38, 97 or 99
//!   as_str() -> &str                                 the two digits
//! domain::fy::InvoiceDate
//!   parse(&str) -> Result<InvoiceDate, DomainError>  strictly YYYY-MM-DD, real calendar date
//!   as_str() -> String                               the same YYYY-MM-DD text
//!   financial_year() -> FinancialYear
//! domain::fy::FinancialYear
//!   start_year() -> u16                              April to March, named by starting year
//!   to_string() (Display)                            the start year in decimal, no padding
//! domain::number::InvoiceNumber
//!   parse(&str) -> Result<InvoiceNumber, DomainError>  1 to 16 of A-Z a-z 0-9 / -
//!   as_str() -> &str                                 the number as entered
//! ```
//! `DomainError` (domain::error) is `Debug + PartialEq` and gains these variants here:
//! - `BadGstin`: the text is not a 15-character GSTIN of the standard shape. The shape is
//!   2 digits, 5 uppercase letters, 4 digits, 1 uppercase letter, 1 of `1-9A-Z`, the
//!   letter `Z`, 1 of `0-9A-Z`. The check character is not verified.
//! - `BadStateCode`: not two digits, or a number outside 01 to 38, 97, 99.
//! - `BadDate`: not `YYYY-MM-DD`, or not a real calendar date.
//! - `BadInvoiceNumber`: empty, longer than 16 characters, or a character outside the set.
//!
//! All GSTINs below are obviously fake (PAN part `AAAAA0000A`); none is a real registration.
use invoices::domain::error::DomainError;
use invoices::domain::gstin::{Gstin, StateCode};
const FAKE_MAHARASHTRA: &str = "27AAAAA0000A1Z5";
const FAKE_KARNATAKA: &str = "29AAAAA0000A1Z5";
const FAKE_DELHI: &str = "07BBBBB1111B1Z6";
// ---- GSTIN (I7.1, I7.2) ----
#[test]
fn well_formed_fake_gstins_are_accepted_and_state_code_is_first_two_digits() {
    for (text, state) in [
        (FAKE_MAHARASHTRA, "27"),
        (FAKE_KARNATAKA, "29"),
        (FAKE_DELHI, "07"),
    ] {
        let gstin = Gstin::parse(text).unwrap();
        assert_eq!(gstin.as_str(), text);
        assert_eq!(gstin.state_code(), StateCode::parse(state).unwrap());
        assert_eq!(gstin.state_code().as_str(), state);
    }
}
#[test]
fn malformed_gstin_rejected() {
    let bad = [
        "",                       // empty
        "27AAAAA0000A1Z",         // 14 characters
        "27AAAAA0000A1Z55",       // 16 characters
        "27AAAAA0000A1Z5 ",       // trailing space
        " 27AAAAA0000A1Z5",       // leading space
        "27aaaaa0000a1z5",        // lowercase is not folded
        "27AAAAA0000A1X5",        // 14th character must be Z
        "27AAAAA0000A0Z5",        // 13th character must be 1-9 or A-Z, not 0
        "27AAAA10000A1Z5",        // digit where a PAN letter belongs
        "27AAAAAA000A1Z5",        // letter where a PAN digit belongs
        "27AAAAA00001AZ5",        // digit where the PAN check letter belongs
        "2XAAAAA0000A1Z5",        // state part is not two digits
        "AA7AAAA0000A1Z5",        // letters in the state part
        "27AAAAA0000A1Z-",        // punctuation in the last position
        "27AAAAA0000A1Z\u{0663}", // non-ASCII digit
        "00AAAAA0000A1Z5",        // State_Code 00 does not exist
        "39AAAAA0000A1Z5",        // State_Code 39 does not exist
    ];
    for text in bad {
        assert_eq!(
            Gstin::parse(text),
            Err(DomainError::BadGstin),
            "{text:?} must be rejected"
        );
    }
}

#[test]
fn state_code_accepts_only_known_two_digit_codes() {
    for ok in ["01", "07", "27", "29", "38", "97", "99"] {
        assert_eq!(StateCode::parse(ok).unwrap().as_str(), ok);
    }
    for bad in [
        "",
        "0",
        "7",
        "027",
        "00",
        "39",
        "96",
        "98",
        "AB",
        "2A",
        " 7",
        "\u{0662}\u{0667}",
    ] {
        assert_eq!(
            StateCode::parse(bad),
            Err(DomainError::BadStateCode),
            "{bad:?}"
        );
    }
}

#[test]
fn state_code_differs_between_states_and_equals_within_one() {
    let a = Gstin::parse(FAKE_MAHARASHTRA).unwrap();
    let b = Gstin::parse("27CCCCC2222C1Z7").unwrap();
    let c = Gstin::parse(FAKE_KARNATAKA).unwrap();
    assert_eq!(a.state_code(), b.state_code());
    assert_ne!(a.state_code(), c.state_code());
}

// ---- optional buyer GSTIN (I7.3) ----

#[test]
fn buyer_gstin_is_optional_for_a_consumer_sale() {
    assert_eq!(Gstin::parse_optional(None), Ok(None));
}

#[test]
fn buyer_gstin_when_present_is_validated() {
    let some = Gstin::parse_optional(Some(FAKE_KARNATAKA))
        .unwrap()
        .unwrap();
    assert_eq!(some.as_str(), FAKE_KARNATAKA);
    assert_eq!(
        Gstin::parse_optional(Some("27AAAAA0000A1Z")),
        Err(DomainError::BadGstin)
    );
    // An empty string is a malformed GSTIN, not "no GSTIN".
    assert_eq!(Gstin::parse_optional(Some("")), Err(DomainError::BadGstin));
}
