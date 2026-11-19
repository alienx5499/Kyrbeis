//! Cache headers. Ledger reads revalidate on every request (`no-cache` plus a
//! strong ETag of the body), so a cached revision can never hide a tampered
//! row; everything else, including errors and unknown routes, is `no-store`.
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

/// Outermost layer: any response without a cache policy is never stored.
pub async fn default_no_store(req: Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    resp.headers_mut()
        .entry(CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    resp
}

/// Route layer for ledger reads: tag a 200 body and answer a match with 304.
pub async fn revalidate(req: Request, next: Next) -> Response {
    let inm = req.headers().get(IF_NONE_MATCH).cloned();
    let resp = next.run(req).await;
    if resp.status() != StatusCode::OK {
        return resp;
    }
    let (mut parts, body) = resp.into_parts();
    let Ok(bytes) = to_bytes(body, usize::MAX).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let etag = format!("\"{}\"", hex::encode(Sha256::digest(&bytes)));
    let tag = HeaderValue::from_str(&etag).expect("hex is a valid header value");
    let matched = inm.is_some_and(|v| matches(&v, &etag));
    parts.headers.insert(ETAG, tag);
    parts
        .headers
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    if matched {
        parts.status = StatusCode::NOT_MODIFIED;
        parts.headers.remove(axum::http::header::CONTENT_LENGTH);
        return Response::from_parts(parts, Body::empty());
    }
    Response::from_parts(parts, Body::from(bytes))
}

/// If-None-Match uses the weak comparison (RFC 9110 13.1.2): `*` or any
/// listed tag equal to ours once a `W/` prefix is dropped.
fn matches(header: &HeaderValue, etag: &str) -> bool {
    header.to_str().is_ok_and(|v| {
        v.split(',')
            .map(str::trim)
            .any(|t| t == "*" || t.trim_start_matches("W/") == etag)
    })
}
