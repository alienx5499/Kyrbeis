// proves API-1.6, API-6.1, API-6.2: the route table drives the router and the
// OpenAPI document; POST routes are writes and GET routes are reads.
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::openapi::document;
use kyrbeis_api::router::router;
use kyrbeis_api::routes::table::route_table;
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

const EXPECTED: [(&str, &str); 15] = [
    ("post", "/ledgers"),
    ("post", "/ledgers/{l}/tables"),
    ("post", "/ledgers/{l}/blocks"),
    ("post", "/ledgers/{l}/digests"),
    ("post", "/sandbox"),
    ("get", "/ledgers/{l}/documents/{t}/{id}"),
    ("get", "/ledgers/{l}/documents/{t}/{id}/history"),
    ("get", "/ledgers/{l}/documents/{t}/{id}/head"),
    ("get", "/ledgers/{l}/digests"),
    ("get", "/ledgers/{l}/proofs/inclusion"),
    ("get", "/ledgers/{l}/proofs/consistency"),
    ("get", "/ledgers/{l}/anchors/{digest_id}"),
    ("get", "/ledgers/{l}/verify"),
    ("get", "/health"),
    ("get", "/openapi.json"),
];

#[test]
fn every_route_in_openapi() {
    let table = route_table();
    let doc = document(&table);
    assert!(doc["openapi"].as_str().unwrap().starts_with("3."));
    for def in &table {
        let method = def.method.as_str().to_lowercase();
        let op = &doc["paths"][def.path][method.as_str()];
        assert!(
            op.is_object(),
            "{} {} missing from OpenAPI",
            def.method,
            def.path
        );
        assert_eq!(op["summary"], def.summary);
    }
}

#[test]
fn table_covers_the_api_2_routes_exactly() {
    let mut have: Vec<(String, String)> = route_table()
        .iter()
        .map(|d| (d.method.as_str().to_lowercase(), d.path.to_string()))
        .collect();
    have.sort();
    have.dedup();
    let mut want: Vec<(String, String)> = EXPECTED
        .iter()
        .map(|(m, p)| (m.to_string(), p.to_string()))
        .collect();
    want.sort();
    want.dedup();
    assert_eq!(have, want);
}

#[test]
fn post_routes_are_writes_and_get_routes_are_reads() {
    for def in route_table() {
        match def.method {
            // NFR-1.6: POST /sandbox is the documented public exception to API-1.6.
            Method::POST if def.path == "/sandbox" => assert!(!def.write),
            Method::POST => assert!(def.write, "POST {} must be a write", def.path),
            Method::GET => assert!(!def.write, "GET {} must be a read", def.path),
            ref m => panic!("unexpected method {m} on {}", def.path),
        }
    }
}

#[tokio::test]
async fn openapi_json_is_served_and_matches_the_table() {
    let app = router(Arc::new(MemoryWiring::new()), &HttpConfig::default());
    let req = Request::builder()
        .uri("/openapi.json")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let served: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(served, document(&route_table()));
}

#[tokio::test]
async fn root_redirects_to_the_home_url_only_when_set() {
    use kyrbeis_api::router::with_home;
    let get_root = |app: axum::Router| async move {
        app.oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap()
    };
    let base = || router(Arc::new(MemoryWiring::new()), &HttpConfig::default());
    let resp = get_root(with_home(base(), Some("https://kyrbeis.vercel.app"))).await;
    assert_eq!(resp.status(), StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(resp.headers()["location"], "https://kyrbeis.vercel.app");
    let resp = get_root(with_home(base(), None)).await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
