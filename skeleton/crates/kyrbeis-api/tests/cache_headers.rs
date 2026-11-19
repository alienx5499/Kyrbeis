// proves the cache rules: ledger reads revalidate every time (no-cache + a
// strong body ETag, 304 on a match); live routes and anything unclassified
// are never stored, so a cached revision cannot hide a tampered row.
use crate::support::rig::*;
use axum::body::Body;
use axum::http::{Method, Request, Response, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

async fn raw(app: &axum::Router, method: Method, uri: &str, inm: Option<&str>) -> Response<Body> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer placeholder-write-token")
        .header("content-type", "application/json");
    if let Some(tag) = inm {
        req = req.header("if-none-match", tag);
    }
    let body = if req.method_ref() == Some(&Method::POST) {
        Body::from(json!({}).to_string())
    } else {
        Body::empty()
    };
    app.clone().oneshot(req.body(body).unwrap()).await.unwrap()
}

fn header(r: &Response<Body>, name: &str) -> Option<String> {
    r.headers()
        .get(name)
        .map(|v| v.to_str().unwrap().to_string())
}

async fn seeded() -> (axum::Router, String, String) {
    let app = app();
    let l = ledger(&app).await;
    let id = doc();
    block(&app, &l, put(&id, 1, None)).await;
    (app, l, id)
}

#[tokio::test]
async fn ledger_reads_send_no_cache_and_a_body_etag() {
    let (app, l, id) = seeded().await;
    raw(&app, Method::POST, &format!("/ledgers/{l}/digests"), None).await;
    for uri in [
        format!("/ledgers/{l}/digests"),
        format!("/ledgers/{l}/documents/invoices/{id}"),
        format!("/ledgers/{l}/documents/invoices/{id}/history"),
    ] {
        let r = raw(&app, Method::GET, &uri, None).await;
        assert_eq!(r.status(), StatusCode::OK, "{uri}");
        assert_eq!(
            header(&r, "cache-control").as_deref(),
            Some("no-cache"),
            "{uri}"
        );
        let etag = header(&r, "etag").expect("etag");
        let body = r.into_body().collect().await.unwrap().to_bytes();
        let want = format!("\"{}\"", hex::encode(Sha256::digest(&body)));
        assert_eq!(etag, want, "{uri}");
    }
}

#[tokio::test]
async fn matching_if_none_match_gets_304_with_empty_body() {
    let (app, l, id) = seeded().await;
    let uri = format!("/ledgers/{l}/documents/invoices/{id}");
    let first = raw(&app, Method::GET, &uri, None).await;
    let etag = header(&first, "etag").expect("etag");
    let again = raw(&app, Method::GET, &uri, Some(&etag)).await;
    assert_eq!(again.status(), StatusCode::NOT_MODIFIED);
    assert_eq!(header(&again, "etag").as_deref(), Some(etag.as_str()));
    assert_eq!(header(&again, "cache-control").as_deref(), Some("no-cache"));
    assert!(
        again
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty()
    );
}

#[tokio::test]
async fn changed_revision_misses_the_old_etag() {
    let (app, l, id) = seeded().await;
    let uri = format!("/ledgers/{l}/documents/invoices/{id}");
    let old = header(&raw(&app, Method::GET, &uri, None).await, "etag").unwrap();
    block(&app, &l, put(&id, 2, Some(0))).await;
    let r = raw(&app, Method::GET, &uri, Some(&old)).await;
    assert_eq!(r.status(), StatusCode::OK);
    assert_ne!(header(&r, "etag").unwrap(), old);
}

#[tokio::test]
async fn verify_and_anchor_routes_send_no_store() {
    let (app, l, id) = seeded().await;
    let r = raw(&app, Method::POST, &format!("/ledgers/{l}/digests"), None).await;
    let digest: serde_json::Value =
        serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let d = digest["id"].as_str().unwrap();
    for uri in [
        format!("/ledgers/{l}/verify"),
        format!("/ledgers/{l}/anchors/{d}"),
        format!("/ledgers/{l}/documents/invoices/{id}/head?digest={d}"),
        "/health".to_string(),
    ] {
        let r = raw(&app, Method::GET, &uri, None).await;
        assert_eq!(
            header(&r, "cache-control").as_deref(),
            Some("no-store"),
            "{uri}"
        );
        assert!(header(&r, "etag").is_none(), "{uri}");
    }
}

#[tokio::test]
async fn posts_send_no_store() {
    let app = app();
    let r = raw(&app, Method::POST, "/ledgers", None).await;
    assert_eq!(header(&r, "cache-control").as_deref(), Some("no-store"));
    let r = raw(&app, Method::POST, "/sandbox", None).await;
    assert_eq!(header(&r, "cache-control").as_deref(), Some("no-store"));
}

#[tokio::test]
async fn unclassified_and_failed_reads_default_to_no_store() {
    let (app, l, _) = seeded().await;
    let r = raw(&app, Method::GET, "/no/such/route", None).await;
    assert_eq!(header(&r, "cache-control").as_deref(), Some("no-store"));
    let missing = format!("/ledgers/{l}/documents/invoices/{}", doc());
    let r = raw(&app, Method::GET, &missing, None).await;
    assert_eq!(r.status(), StatusCode::NOT_FOUND);
    assert_eq!(header(&r, "cache-control").as_deref(), Some("no-store"));
    assert!(header(&r, "etag").is_none());
}
