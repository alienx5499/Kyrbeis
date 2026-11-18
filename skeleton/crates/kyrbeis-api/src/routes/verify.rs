//! `GET /ledgers/{l}/verify` and `GET /ledgers/{l}/anchors/{digest_id}`.
use super::ledger_id;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::json::anchor::{AnchorJson, anchor_json};
use crate::json::report::{ReportJson, report_json};
use axum::Json;
use axum::extract::{Path, State};
use kyrbeis_ledger::domain::journal::DigestId;

pub async fn verify(
    State(s): State<AppState>,
    Path(l): Path<String>,
) -> Result<Json<ReportJson>, ApiError> {
    let report = s.verifier().verify(&ledger_id(l)).await?;
    Ok(Json(report_json(&report)))
}

pub async fn anchor(
    State(s): State<AppState>,
    Path((l, digest)): Path<(String, String)>,
) -> Result<Json<AnchorJson>, ApiError> {
    match s
        .verifier()
        .get_anchor(&ledger_id(l), &DigestId::new(digest))
        .await?
    {
        Some(a) => Ok(Json(anchor_json(&a))),
        None => Err(ApiError::unknown_anchor()),
    }
}
