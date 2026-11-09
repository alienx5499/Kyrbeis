//! JSON request bodies (API-5): 415 unless `application/json`, 413 above
//! 1 MiB, 400 `float_rejected` for any number that is not an integer below
//! 2^53, otherwise 400 `bad_request` on parse failure.
use super::error::ApiError;
use axum::body::to_bytes;
use axum::extract::{FromRequest, Request};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub const MAX_BODY: usize = 1_048_576;
const MAX_SAFE: u64 = 1 << 53;

pub struct JsonBody<T>(pub T);

fn is_json(req: &Request) -> bool {
    req.headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json"))
}

fn too_long(req: &Request) -> bool {
    req.headers()
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .is_some_and(|n| n > MAX_BODY as u64)
}

/// True when the value holds a number that is not an integer below 2^53.
pub fn has_bad_number(v: &Value) -> bool {
    match v {
        Value::Number(n) => match (n.as_u64(), n.as_i64()) {
            (Some(u), _) => u >= MAX_SAFE,
            (None, Some(i)) => i.unsigned_abs() >= MAX_SAFE,
            _ => true,
        },
        Value::Array(a) => a.iter().any(has_bad_number),
        Value::Object(o) => o.values().any(has_bad_number),
        _ => false,
    }
}

impl<S, T> FromRequest<S> for JsonBody<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        if !is_json(&req) {
            return Err(ApiError::unsupported_media_type());
        }
        if too_long(&req) {
            return Err(ApiError::payload_too_large());
        }
        let bytes = to_bytes(req.into_body(), MAX_BODY)
            .await
            .map_err(|_| ApiError::payload_too_large())?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| ApiError::bad_request())?;
        if has_bad_number(&value) {
            return Err(ApiError::float_rejected());
        }
        serde_json::from_value(value)
            .map(JsonBody)
            .map_err(|_| ApiError::bad_request())
    }
}
