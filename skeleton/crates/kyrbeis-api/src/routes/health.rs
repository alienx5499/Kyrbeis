//! `GET /health` and `GET /openapi.json`.
use super::table::route_table;
use crate::openapi::document;
use axum::Json;
use serde_json::{Value, json};

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

pub async fn openapi() -> Json<Value> {
    Json(document(&route_table()))
}
