//! `POST /ledgers/{l}/blocks` (API-2.3, API-2.4).
use super::ledger_id;
use crate::http::body::JsonBody;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::requests::BlockRequest;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};

pub async fn commit_block(
    State(s): State<AppState>,
    Path(l): Path<String>,
    JsonBody(req): JsonBody<BlockRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let height = s.writes().commit_block(&ledger_id(l), req).await?;
    Ok((StatusCode::CREATED, Json(json!({ "height": height.0 }))))
}
