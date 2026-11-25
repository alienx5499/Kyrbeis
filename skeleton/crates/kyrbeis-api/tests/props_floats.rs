// Property 2: floats never reach the journal.
// proves API-5.3
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const TOKEN: &str = "placeholder-write-token";
const LIMIT: u128 = 1 << 53;

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    ctype: bool,
    body: String,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {TOKEN}"));
    if ctype {
        req = req.header("content-type", "application/json");
    }
    let resp = app
        .clone()
        .oneshot(req.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Writes one block whose `data` is the given JSON text. Returns the status
/// and the number of revisions stored for the document afterwards.
async fn run(data: String) -> (StatusCode, Value, usize) {
    let cfg = HttpConfig {
        token: Some(TOKEN.into()),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    let app = router(Arc::new(MemoryWiring::new()), &cfg);
    let (_, v) = call(
        &app,
        Method::POST,
        "/ledgers",
        true,
        json!({"name": "books"}).to_string(),
    )
    .await;
    let l = v["id"].as_str().unwrap().to_string();
    let t = json!({"name": "invoices"}).to_string();
    call(&app, Method::POST, &format!("/ledgers/{l}/tables"), true, t).await;

    let id = uuid::Uuid::new_v4();
    let body = format!(
        r#"{{"writes":[{{"table":"invoices","document_id":"{id}","op":"put","data":{data},"actor":"t"}}]}}"#
    );
    let (status, v) = call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        true,
        body,
    )
    .await;
    let uri = format!("/ledgers/{l}/documents/invoices/{id}/history");
    let (hs, hv) = call(&app, Method::GET, &uri, false, String::new()).await;
    let rows = if hs == StatusCode::OK {
        hv.as_array().map_or(0, Vec::len)
    } else {
        0
    };
    (status, v, rows)
}

/// A JSON number literal that the router must reject.
fn bad_number() -> impl Strategy<Value = String> {
    prop_oneof![
        (any::<i32>(), "[0-9]{1,9}").prop_map(|(i, f)| format!("{i}.{f}")),
        (any::<i32>(), 0u32..8).prop_map(|(i, e)| format!("{i}e{e}")),
        (LIMIT..=u64::MAX as u128).prop_map(|m| m.to_string()),
        (LIMIT..=1u128 << 63).prop_map(|m| format!("-{m}")),
    ]
}

fn good_number() -> impl Strategy<Value = String> {
    (-(LIMIT as i64 - 1)..LIMIT as i64).prop_map(|n| n.to_string())
}

/// Places the bad number at a random depth among integer neighbours.
fn data_with_bad() -> impl Strategy<Value = String> {
    (bad_number(), good_number(), good_number(), 0u8..4).prop_map(
        |(bad, a, b, shape)| match shape {
            0 => format!(r#"{{"n":{bad}}}"#),
            1 => format!(r#"{{"a":{a},"b":[{b},{bad}]}}"#),
            2 => format!(r#"{{"a":[{a},{{"c":{{"d":{bad}}}}}],"b":{b}}}"#),
            _ => format!(r#"{{"s":"x","l":[[{a}],[{bad}]],"b":{b}}}"#),
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_floats.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn floats_never_reach_the_journal(data in data_with_bad()) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let (status, body, rows) = rt.block_on(run(data));
        prop_assert_eq!(status, StatusCode::BAD_REQUEST);
        prop_assert_eq!(body["error"].as_str(), Some("float_rejected"));
        prop_assert_eq!(rows, 0);
    }
}
