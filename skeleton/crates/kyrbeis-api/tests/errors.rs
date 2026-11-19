// proves API-3.1 to API-3.6: every error maps to a fixed status, code and message.
use axum::http::StatusCode;
use axum::response::IntoResponse;
use http_body_util::BodyExt;
use kyrbeis_api::http::error::ApiError;
use kyrbeis_hash::HashError;
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_ledger::{AppError, MerkleError};
use kyrbeis_verification::app::VerifyError;

fn journal_all() -> Vec<(JournalError, u16, &'static str)> {
    vec![
        (JournalError::EmptyBlock, 400, "empty_block"),
        (JournalError::UnknownTable, 404, "unknown_table"),
        (JournalError::TableExists, 409, "table_exists"),
        (JournalError::InvalidTableName, 400, "invalid_table_name"),
        (JournalError::VersionConflict, 409, "version_conflict"),
        (JournalError::WriteAfterDelete, 409, "document_deleted"),
        (JournalError::DeleteMissing, 404, "unknown_document"),
        (
            JournalError::DuplicateDocumentInBlock,
            400,
            "duplicate_document",
        ),
        (JournalError::EmptyLedger, 409, "empty_ledger"),
        (
            JournalError::Hash(HashError::FloatNotAllowed),
            400,
            "bad_request",
        ),
        (
            JournalError::Merkle(MerkleError::InvalidRange),
            500,
            "internal",
        ),
    ]
}

fn check(e: ApiError, status: u16, code: &str) {
    assert_eq!(e.status, StatusCode::from_u16(status).unwrap(), "{code}");
    assert_eq!(e.code, code);
    assert!(!e.message.is_empty() && e.message.len() <= 200);
}

#[test]
fn journal_errors_map_per_table() {
    for (err, status, code) in journal_all() {
        check(ApiError::from(AppError::Journal(err.clone())), status, code);
        check(ApiError::from(err), status, code);
    }
}

#[test]
fn app_errors_map_per_table() {
    check(
        ApiError::from(AppError::UnknownLedger),
        404,
        "unknown_ledger",
    );
    check(
        ApiError::from(AppError::UnknownDigest),
        404,
        "unknown_digest",
    );
    check(
        ApiError::from(AppError::ProofOutOfRange),
        400,
        "proof_out_of_range",
    );
    check(ApiError::from(AppError::DigestExists), 409, "digest_exists");
    check(ApiError::from(AppError::Store("x".into())), 500, "internal");
}

#[test]
fn verify_errors_map_per_table() {
    check(ApiError::from(VerifyError::BadClock), 500, "internal");
    check(
        ApiError::from(VerifyError::Port(AppError::UnknownLedger)),
        404,
        "unknown_ledger",
    );
    check(
        ApiError::from(VerifyError::Port(AppError::Store("x".into()))),
        500,
        "internal",
    );
}

#[test]
fn constructors_use_fixed_codes() {
    check(ApiError::unknown_document(), 404, "unknown_document");
    check(ApiError::unknown_anchor(), 404, "unknown_anchor");
    check(ApiError::bad_request(), 400, "bad_request");
    check(ApiError::internal(), 500, "internal");
}

#[test]
fn sandbox_errors_map_per_table() {
    use kyrbeis_sandbox::domain::error::SandboxError;
    check(ApiError::sandbox_disabled(), 503, "sandbox_disabled");
    check(
        ApiError::sandbox_rate_limited(),
        429,
        "sandbox_rate_limited",
    );
    check(
        ApiError::from(SandboxError::Disabled),
        503,
        "sandbox_disabled",
    );
    check(ApiError::from(SandboxError::Store), 500, "internal");
    check(
        ApiError::from(SandboxError::TamperMismatch),
        500,
        "internal",
    );
}

#[test]
fn internal_message_is_fixed() {
    assert_eq!(ApiError::internal().message, "internal error");
}

async fn body_of(e: ApiError) -> (StatusCode, String) {
    let resp = e.into_response();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn error_body_has_error_and_message_only() {
    let (status, text) = body_of(ApiError::from(AppError::UnknownLedger)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let obj = v.as_object().unwrap();
    assert_eq!(obj.len(), 2);
    assert_eq!(obj["error"], "unknown_ledger");
    assert!(obj["message"].as_str().unwrap().len() <= 200);
}

#[tokio::test]
async fn error_body_has_no_sql() {
    let leak = "SELECT * FROM revisions WHERE postgres://user:pw@db.example/x /etc/passwd";
    let errs = [
        ApiError::from(AppError::Store(leak.into())),
        ApiError::from(VerifyError::Port(AppError::Store(leak.into()))),
    ];
    for e in errs {
        let (status, text) = body_of(e).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let lower = text.to_lowercase();
        for bad in [
            "select", "insert", "update", "delete", "from", "where", "postgres", "http", "/etc",
            "pw",
        ] {
            assert!(!lower.contains(bad), "body leaks {bad}: {text}");
        }
        assert!(text.contains("\"error\":\"internal\""));
        assert!(text.contains("internal error"));
    }
}

// proves S5.1: an anchor-store conflict keeps the status, code and message of
// the journal version conflict it replaces.
#[test]
fn anchor_conflict_is_typed() {
    use kyrbeis_anchoring::app::error::AnchoringError;
    let typed = ApiError::from(AnchoringError::StoreConflict);
    let before = ApiError::from(JournalError::VersionConflict);
    check(
        ApiError::from(AnchoringError::StoreConflict),
        409,
        "version_conflict",
    );
    assert_eq!(typed.message, before.message);
}
