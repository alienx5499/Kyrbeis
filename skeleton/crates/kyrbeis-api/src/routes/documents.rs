//! Document and history reads (API-2.2, API-2.5).
use super::ledger_id;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::json::revision::{RevisionJson, history_json, revision_json};
use axum::Json;
use axum::extract::{Path, State};

pub async fn get_document(
    State(s): State<AppState>,
    Path((l, t, id)): Path<(String, String, String)>,
) -> Result<Json<RevisionJson>, ApiError> {
    match s.reads().get_document(&ledger_id(l), &t, &id).await? {
        Some(r) => Ok(Json(revision_json(&r, false))),
        None => Err(ApiError::unknown_document()),
    }
}

pub async fn get_history(
    State(s): State<AppState>,
    Path((l, t, id)): Path<(String, String, String)>,
) -> Result<Json<Vec<RevisionJson>>, ApiError> {
    let rows = s.reads().get_history(&ledger_id(l), &t, &id).await?;
    Ok(Json(history_json(&rows)))
}
