//! Error mapping (API-3). Messages are fixed strings; no inner `Display` is ever
//! copied into a body, so no SQL, URL or path can leak. Matches are exhaustive.
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_verification::app::VerifyError;
use serde::Serialize;

/// A status, a stable code and a fixed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
    message: &'static str,
}

const fn e(status: StatusCode, code: &'static str, message: &'static str) -> ApiError {
    ApiError {
        status,
        code,
        message,
    }
}

impl ApiError {
    pub const fn internal() -> Self {
        e(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal",
            "internal error",
        )
    }
    pub const fn bad_request() -> Self {
        e(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "the request is malformed",
        )
    }
    pub const fn sandbox_disabled() -> Self {
        e(
            StatusCode::SERVICE_UNAVAILABLE,
            "sandbox_disabled",
            "the sandbox is not available",
        )
    }
    pub const fn sandbox_rate_limited() -> Self {
        e(
            StatusCode::TOO_MANY_REQUESTS,
            "sandbox_rate_limited",
            "too many sandbox requests, try again later",
        )
    }
    pub const fn unauthorized() -> Self {
        e(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "a valid bearer token is required",
        )
    }
    pub const fn write_disabled() -> Self {
        e(
            StatusCode::SERVICE_UNAVAILABLE,
            "write_disabled",
            "writes are disabled",
        )
    }
    pub const fn unsupported_media_type() -> Self {
        e(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            "send application/json",
        )
    }
    pub const fn payload_too_large() -> Self {
        e(
            StatusCode::PAYLOAD_TOO_LARGE,
            "payload_too_large",
            "the body is over 1 MiB",
        )
    }
    pub const fn float_rejected() -> Self {
        e(
            StatusCode::BAD_REQUEST,
            "float_rejected",
            "numbers must be integers below 2^53",
        )
    }
    pub const fn unknown_document() -> Self {
        e(
            StatusCode::NOT_FOUND,
            "unknown_document",
            "the document does not exist",
        )
    }
    pub const fn unknown_anchor() -> Self {
        e(
            StatusCode::NOT_FOUND,
            "unknown_anchor",
            "no anchor exists for this digest",
        )
    }
    pub const fn unknown_ledger() -> Self {
        e(
            StatusCode::NOT_FOUND,
            "unknown_ledger",
            "the ledger does not exist",
        )
    }
}

impl From<JournalError> for ApiError {
    fn from(err: JournalError) -> Self {
        use StatusCode as S;
        match err {
            JournalError::EmptyBlock => e(
                S::BAD_REQUEST,
                "empty_block",
                "a block needs at least one write",
            ),
            JournalError::UnknownTable => {
                e(S::NOT_FOUND, "unknown_table", "the table does not exist")
            }
            JournalError::TableExists => e(S::CONFLICT, "table_exists", "the table already exists"),
            JournalError::InvalidTableName => e(
                S::BAD_REQUEST,
                "invalid_table_name",
                "the table name is not valid",
            ),
            JournalError::VersionConflict => e(
                S::CONFLICT,
                "version_conflict",
                "the expected version does not match",
            ),
            JournalError::WriteAfterDelete => e(
                S::CONFLICT,
                "document_deleted",
                "the document is already deleted",
            ),
            JournalError::DeleteMissing => Self::unknown_document(),
            JournalError::DuplicateDocumentInBlock => e(
                S::BAD_REQUEST,
                "duplicate_document",
                "a block may write each document once",
            ),
            JournalError::EmptyLedger => e(
                S::CONFLICT,
                "empty_ledger",
                "the ledger has no revisions yet",
            ),
            JournalError::Hash(_) => Self::bad_request(),
            JournalError::Merkle(_) => Self::internal(),
        }
    }
}

impl From<AppError> for ApiError {
    fn from(err: AppError) -> Self {
        use StatusCode as S;
        match err {
            AppError::Journal(j) => j.into(),
            AppError::UnknownLedger => Self::unknown_ledger(),
            AppError::UnknownDigest => {
                e(S::NOT_FOUND, "unknown_digest", "the digest does not exist")
            }
            AppError::ProofOutOfRange => e(
                S::BAD_REQUEST,
                "proof_out_of_range",
                "the proof request is out of range",
            ),
            AppError::DigestExists => e(
                S::CONFLICT,
                "digest_exists",
                "a digest already covers this tree size",
            ),
            AppError::Store(_) | AppError::HeaderDisagreement | AppError::HeaderUnavailable => {
                Self::internal()
            }
        }
    }
}

/// The one mapping of anchoring faults. A store conflict answers as the journal
/// version conflict it replaces; every other fault is an internal error, as
/// `AppError::Store` and the header errors were.
impl From<AnchoringError> for ApiError {
    fn from(err: AnchoringError) -> Self {
        match err {
            AnchoringError::StoreConflict => JournalError::VersionConflict.into(),
            AnchoringError::Anchor(_)
            | AnchoringError::HeaderDisagreement
            | AnchoringError::HeaderUnavailable
            | AnchoringError::HeaderSource { .. }
            | AnchoringError::Port(_) => Self::internal(),
        }
    }
}
impl From<VerifyError> for ApiError {
    fn from(err: VerifyError) -> Self {
        match err {
            VerifyError::Port(p) => p.into(),
            VerifyError::BadClock => Self::internal(),
        }
    }
}

impl From<SandboxError> for ApiError {
    fn from(err: SandboxError) -> Self {
        match err {
            SandboxError::Disabled => Self::sandbox_disabled(),
            SandboxError::Store | SandboxError::TamperMismatch => Self::internal(),
        }
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: self.code,
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}
