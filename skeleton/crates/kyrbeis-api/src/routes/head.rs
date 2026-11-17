//! `GET /ledgers/{l}/documents/{t}/{id}/head?digest={id}`: the newest revision of
//! the document with `seq <= tip_seq` of that digest, and its inclusion proof.
//! A query: it only reads, through the `Backend` port.
use super::ledger_id;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use crate::json::head::HeadJson;
use crate::json::proof::inclusion_json;
use crate::json::revision::revision_json;
use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::DigestId;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct HeadQuery {
    digest: String,
}

pub async fn get_head(
    State(s): State<AppState>,
    Path((l, t, id)): Path<(String, String, String)>,
    q: Result<Query<HeadQuery>, QueryRejection>,
) -> Result<Json<HeadJson>, ApiError> {
    let Query(q) = q.map_err(|_| ApiError::bad_request())?;
    let ledger = ledger_id(l);
    let digest_id = DigestId::new(q.digest);
    let digests = s.backend.list_digests(&ledger).await?;
    let tip = digests
        .iter()
        .find(|(id, _)| *id == digest_id)
        .map(|(_, d)| d.tip_seq.0)
        .ok_or(AppError::UnknownDigest)?;
    let history = s.backend.get_history(&ledger, &t, &id).await?;
    let head = history
        .iter()
        .rev()
        .find(|r| r.seq.0 <= tip)
        .ok_or_else(ApiError::unknown_document)?;
    let (proof, leaf) = s
        .backend
        .prove_inclusion(&ledger, head.seq.0, &digest_id)
        .await?;
    let rev = revision_json(head, false);
    Ok(Json(HeadJson {
        version: rev.version,
        seq: rev.seq,
        leaf_hash: rev.leaf_hash,
        inclusion: inclusion_json(&proof, &leaf),
    }))
}
