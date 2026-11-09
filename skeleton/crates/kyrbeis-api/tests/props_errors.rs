// Property 1: error bodies are safe.
// Validates: API-3.1, API-3.5, API-3.6.
use axum::response::IntoResponse;
use http_body_util::BodyExt;
use kyrbeis_api::http::error::ApiError;
use kyrbeis_hash::HashError;
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_ledger::{AppError, MerkleError};
use kyrbeis_verification::app::VerifyError;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

const CODES: &[&str] = &[
    "internal",
    "bad_request",
    "unknown_document",
    "unknown_anchor",
    "unknown_ledger",
    "unknown_digest",
    "unknown_table",
    "empty_block",
    "table_exists",
    "invalid_table_name",
    "version_conflict",
    "document_deleted",
    "duplicate_document",
    "empty_ledger",
    "proof_out_of_range",
];

fn arb_hash() -> impl Strategy<Value = HashError> {
    prop_oneof![
        Just(HashError::FloatNotAllowed),
        Just(HashError::IntegerOutOfRange),
        Just(HashError::InvalidDocumentId),
        Just(HashError::DataOnDelete),
        Just(HashError::MissingDataOnPut),
        Just(HashError::DuplicateKeyAfterNormalization),
    ]
}

fn arb_merkle() -> impl Strategy<Value = MerkleError> {
    prop_oneof![
        Just(MerkleError::IndexOutOfRange),
        Just(MerkleError::SizeOutOfRange),
        Just(MerkleError::InvalidRange),
        Just(MerkleError::InvalidFrontier),
    ]
}

fn arb_journal() -> impl Strategy<Value = JournalError> {
    prop_oneof![
        Just(JournalError::EmptyBlock),
        Just(JournalError::UnknownTable),
        Just(JournalError::TableExists),
        Just(JournalError::InvalidTableName),
        Just(JournalError::VersionConflict),
        Just(JournalError::WriteAfterDelete),
        Just(JournalError::DeleteMissing),
        Just(JournalError::DuplicateDocumentInBlock),
        Just(JournalError::EmptyLedger),
        arb_hash().prop_map(JournalError::Hash),
        arb_merkle().prop_map(JournalError::Merkle),
    ]
}

/// A store message with a unique marker so it cannot occur in a fixed message by chance.
fn arb_leak() -> impl Strategy<Value = String> {
    let part = prop_oneof![
        Just("SELECT * FROM revisions WHERE id = 1".to_string()),
        Just("connect failed for postgres://db.example/x".to_string()),
        Just("https://example.invalid/path".to_string()),
        Just("/etc/passwd".to_string()),
        "\\PC{0,24}",
    ];
    ("[a-z0-9]{0,6}", part).prop_map(|(a, b)| format!("zq9leak{a}{b}"))
}

fn arb_app() -> impl Strategy<Value = (AppError, Option<String>)> {
    prop_oneof![
        arb_journal().prop_map(|j| (AppError::Journal(j), None)),
        Just((AppError::UnknownLedger, None)),
        Just((AppError::UnknownDigest, None)),
        Just((AppError::ProofOutOfRange, None)),
        arb_leak().prop_map(|s| (AppError::Store(s.clone()), Some(s))),
    ]
}

fn arb_error() -> impl Strategy<Value = (ApiError, Option<String>)> {
    prop_oneof![
        arb_app().prop_map(|(a, s)| (ApiError::from(a), s)),
        arb_journal().prop_map(|j| (ApiError::from(j), None)),
        arb_app().prop_map(|(a, s)| (ApiError::from(VerifyError::Port(a)), s)),
        Just((ApiError::from(VerifyError::BadClock), None)),
    ]
}

fn render(e: ApiError) -> (u16, serde_json::Value, String) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(async {
        let resp = e.into_response();
        let status = resp.status().as_u16();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        (status, serde_json::from_str(&text).unwrap(), text)
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_errors.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves API-3.1, API-3.5, API-3.6
    #[test]
    fn error_bodies_are_safe((err, leak) in arb_error()) {
        let (status, json, text) = render(err);
        prop_assert!((400..600).contains(&status));
        let obj = json.as_object().unwrap();
        prop_assert_eq!(obj.len(), 2);
        let code = obj["error"].as_str().unwrap();
        prop_assert!(CODES.contains(&code), "code {} not in fixed set", code);
        prop_assert!(obj["message"].as_str().unwrap().chars().count() <= 200);
        if let Some(s) = leak {
            prop_assert!(!text.contains(&s), "body leaks store text: {}", text);
        }
    }
}
