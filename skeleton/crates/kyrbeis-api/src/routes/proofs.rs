//! Inclusion and consistency proofs (API-2.2, API-2.6).
use super::ledger_id;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::json::proof::{ConsistencyJson, InclusionJson, consistency_json, inclusion_json};
use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use kyrbeis_ledger::domain::journal::DigestId;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct InclusionQuery {
    seq: u64,
    digest: String,
}

#[derive(Deserialize)]
pub struct ConsistencyQuery {
    from: String,
    to: String,
}

pub async fn inclusion(
    State(s): State<AppState>,
    Path(l): Path<String>,
    q: Result<Query<InclusionQuery>, QueryRejection>,
) -> Result<Json<InclusionJson>, ApiError> {
    let Query(q) = q.map_err(|_| ApiError::bad_request())?;
    let (proof, leaf) = s
        .reads()
        .prove_inclusion(&ledger_id(l), q.seq, &DigestId::new(q.digest))
        .await?;
    Ok(Json(inclusion_json(&proof, &leaf)))
}

pub async fn consistency(
    State(s): State<AppState>,
    Path(l): Path<String>,
    q: Result<Query<ConsistencyQuery>, QueryRejection>,
) -> Result<Json<ConsistencyJson>, ApiError> {
    let Query(q) = q.map_err(|_| ApiError::bad_request())?;
    let proof = s
        .reads()
        .prove_consistency(&ledger_id(l), &DigestId::new(q.from), &DigestId::new(q.to))
        .await?;
    Ok(Json(consistency_json(&proof)))
}
