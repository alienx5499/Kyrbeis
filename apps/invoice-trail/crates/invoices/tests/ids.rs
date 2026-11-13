//! Document ids: Invoice_Id and Index_Document id (requirements I4.1, I4.2, I9.1).
//!
//! Task 5.2 implements exactly the API used here:
//!
//! ```text
//! domain::ids::uuid_from_sha256(bytes: &[u8]) -> String
//!     SHA-256 of `bytes`, first 16 bytes, lowercase hex in 8-4-4-4-12 groups.
//! domain::ids::invoice_id(&Gstin, FinancialYear, &InvoiceNumber) -> String
//!     uuid_from_sha256 of UTF-8 `<gstin>|<fy>|<number>` (fy in decimal, no padding).
//! domain::ids::index_id(FinancialYear) -> String
//!     uuid_from_sha256 of UTF-8 `index|<fy>`.
//! ```
//!
//! Expected values come from `verifier/fixtures/ids.json`, computed with `shasum -a 256`.

use invoices::domain::fy::{FinancialYear, InvoiceDate};
use invoices::domain::gstin::Gstin;
use invoices::domain::ids::{index_id, invoice_id, uuid_from_sha256};
use invoices::domain::number::InvoiceNumber;
use proptest::prelude::*;
use serde_json::Value;

fn vectors() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verifier/fixtures/ids.json"
    );
    let text = std::fs::read_to_string(path).expect("read ids.json");
    serde_json::from_str(&text).expect("parse ids.json")
}

fn fy(year: u64) -> FinancialYear {
    InvoiceDate::parse(&format!("{year:04}-04-01"))
        .expect("date")
        .financial_year()
}

fn is_lower_hyphenated_uuid(s: &str) -> bool {
    let groups: Vec<&str> = s.split('-').collect();
    let lens: Vec<usize> = groups.iter().map(|g| g.len()).collect();
    lens == [8, 4, 4, 4, 12]
        && groups
            .iter()
            .all(|g| g.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')))
}

#[test]
fn invoice_id_is_valid_uuid() {
    let v = vectors();
    let rows = v["invoices"].as_array().expect("invoices");
    assert!(!rows.is_empty());
    for row in rows {
        let gstin = Gstin::parse(row["gstin"].as_str().unwrap()).unwrap();
        let number = InvoiceNumber::parse(row["number"].as_str().unwrap()).unwrap();
        let year = row["fy"].as_u64().unwrap();
        let expected = row["uuid"].as_str().unwrap();
        let got = invoice_id(&gstin, fy(year), &number);
        assert!(is_lower_hyphenated_uuid(&got), "not a uuid: {got}");
        assert_eq!(got, expected);
        assert_eq!(
            uuid_from_sha256(row["input"].as_str().unwrap().as_bytes()),
            expected
        );
    }
}

#[test]
fn index_id_matches_vectors() {
    let v = vectors();
    let rows = v["indexes"].as_array().expect("indexes");
    assert!(!rows.is_empty());
    for row in rows {
        let year = row["fy"].as_u64().unwrap();
        let expected = row["uuid"].as_str().unwrap();
        assert_eq!(index_id(fy(year)), expected);
        assert_eq!(
            uuid_from_sha256(row["input"].as_str().unwrap().as_bytes()),
            expected
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // Feature: invoice-trail, Property 7: Ids are valid and deterministic
    // proves I4
    #[test]
    fn ids_are_valid_and_deterministic(
        state in 1u32..=38,
        mid in "[A-Z]{5}[0-9]{4}[A-Z][1-9A-Z]Z[0-9A-Z]",
        year in 1000u64..=9000,
        number in "[A-Za-z0-9/-]{1,16}",
    ) {
        let gstin = Gstin::parse(&format!("{state:02}{mid}")).unwrap();
        let number = InvoiceNumber::parse(&number).unwrap();
        let first = invoice_id(&gstin, fy(year), &number);
        let second = invoice_id(&gstin, fy(year), &number);
        prop_assert!(is_lower_hyphenated_uuid(&first), "not a uuid: {}", first);
        prop_assert_eq!(&first, &second);
        let index = index_id(fy(year));
        prop_assert!(is_lower_hyphenated_uuid(&index));
        prop_assert_eq!(index, index_id(fy(year)));
    }
}
