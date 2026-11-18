//! `POST` and `GET /ledgers/{l}/digests` (API-2.1, API-2.4, LOOP-1.3).
use super::ledger_id;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::json::digest::{DigestJson, digest_json};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};

pub async fn issue_digest(
    State(s): State<AppState>,
    Path(l): Path<String>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let id = s.writes().issue_digest(&ledger_id(l)).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id.as_str() }))))
}

pub async fn list_digests(
    State(s): State<AppState>,
    Path(l): Path<String>,
) -> Result<Json<Vec<DigestJson>>, ApiError> {
    let rows = s.reads().list_digests(&ledger_id(l)).await?;
    Ok(Json(
        rows.iter().map(|(id, d)| digest_json(id, d)).collect(),
    ))
}
