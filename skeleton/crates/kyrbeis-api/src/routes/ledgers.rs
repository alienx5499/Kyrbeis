//! `POST /ledgers` and `POST /ledgers/{l}/tables` (API-2.1, API-2.4).
use super::ledger_id;
use crate::http::body::JsonBody;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::requests::{CreateLedgerRequest, CreateTableRequest};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde_json::{Value, json};

pub async fn create_ledger(
    State(s): State<AppState>,
    JsonBody(req): JsonBody<CreateLedgerRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let id = s.writes().create_ledger(req.name).await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id.as_str() }))))
}

pub async fn create_table(
    State(s): State<AppState>,
    Path(l): Path<String>,
    JsonBody(req): JsonBody<CreateTableRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let name = req.name.clone();
    s.writes().create_table(&ledger_id(l), req.name).await?;
    Ok((StatusCode::CREATED, Json(json!({ "name": name }))))
}
