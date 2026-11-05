//! Property 1: value validation matches its definition (JRN-1.2, JRN-1.3).

use kyrbeis_hash::HashError;
use kyrbeis_ledger::domain::journal::{DocumentId, JournalError, TableName};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_types_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// Independent rule: 1 to 63 characters, each in a-z, 0-9 or `_`.
fn table_name_expected(s: &str) -> bool {
    let n = s.chars().count();
    (1..=63).contains(&n) && s.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

/// Independent rule: lowercase hyphenated UUID, 8-4-4-4-12 hex digits.
fn document_id_expected(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, &c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => matches!(c, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// Strings drawn mostly from the valid alphabet, with some near-miss characters.
fn table_like() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z0-9_]{0,70}",
        "[a-zA-Z0-9_ .\\-é日]{0,70}",
        any::<String>(),
    ]
}

/// UUID-shaped strings with a chance of wrong case, wrong length or bad characters.
fn uuid_like() -> impl Strategy<Value = String> {
    prop_oneof![
        "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
        "[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
        "[0-9a-f]{8}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{4}-?[0-9a-f]{12}",
        "[0-9a-fg-]{30,40}",
        "\\{?[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\\}?",
        "(urn:uuid:)?[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
        any::<String>(),
    ]
}

proptest! {
    #![proptest_config(config())]

    // proves JRN-1.2
    #[test]
    fn table_name_succeeds_exactly_when_valid(s in table_like()) {
        let got = TableName::new(&s);
        if table_name_expected(&s) {
            let t = got.expect("valid name must be accepted");
            prop_assert_eq!(t.as_str(), s.as_str());
        } else {
            prop_assert_eq!(got, Err(JournalError::InvalidTableName));
        }
    }

    // proves JRN-1.2
    #[test]
    fn table_name_length_boundary(n in 0usize..=80, c in prop::sample::select(vec!['a', '0', '_'])) {
        let s: String = std::iter::repeat_n(c, n).collect();
        prop_assert_eq!(TableName::new(&s).is_ok(), (1..=63).contains(&n));
    }

    // proves JRN-1.3
    #[test]
    fn document_id_matches_hash_rule(s in uuid_like()) {
        let got = DocumentId::new(&s);
        if document_id_expected(&s) {
            let d = got.expect("valid id must be accepted");
            prop_assert_eq!(d.as_str(), s.as_str());
        } else {
            prop_assert_eq!(got, Err(JournalError::Hash(HashError::InvalidDocumentId)));
        }
    }
}
