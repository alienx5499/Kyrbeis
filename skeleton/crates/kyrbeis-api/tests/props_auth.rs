// Property 3: write authorization.
// proves API-4.1, API-4.2, API-4.4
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

const SETUP_TOKEN: &str = "placeholder-setup-token";

async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    auth: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(a) = auth {
        req = req.header("authorization", a);
    }
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn cfg(token: Option<String>) -> HttpConfig {
    HttpConfig {
        token,
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    }
}

/// Returns the status of the attempted block write and the number of
/// revisions the store holds for that document afterwards.
async fn run(token: Option<String>, header: Option<String>) -> (StatusCode, usize) {
    let wiring = Arc::new(MemoryWiring::new());
    let setup = router(wiring.clone(), &cfg(Some(SETUP_TOKEN.into())));
    let bearer = format!("Bearer {SETUP_TOKEN}");
    let (s, v) = call(
        &setup,
        Method::POST,
        "/ledgers",
        Some(&bearer),
        Some(json!({"name": "books"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let l = v["id"].as_str().unwrap().to_string();
    let (s, _) = call(
        &setup,
        Method::POST,
        &format!("/ledgers/{l}/tables"),
        Some(&bearer),
        Some(json!({"name": "invoices"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);

    let id = uuid::Uuid::new_v4().to_string();
    let w = json!({"table": "invoices", "document_id": id, "op": "put",
        "data": {"n": 1}, "actor": "tester", "reason": "r"});
    let under_test = router(wiring.clone(), &cfg(token));
    let (status, _) = call(
        &under_test,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        header.as_deref(),
        Some(json!({"writes": [w]})),
    )
    .await;

    let uri = format!("/ledgers/{l}/documents/invoices/{id}/history");
    let (hs, hv) = call(&setup, Method::GET, &uri, None, None).await;
    let rows = if hs == StatusCode::OK {
        hv.as_array().map_or(0, Vec::len)
    } else {
        0
    };
    (status, rows)
}

fn token_strategy() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        Just(None),
        Just(Some(String::new())),
        "[ -~]{1,12}".prop_map(Some),
    ]
}

fn header_strategy(token: Option<String>) -> impl Strategy<Value = Option<String>> {
    let t = token.unwrap_or_default();
    prop_oneof![
        Just(None),
        "[ -~]{0,16}".prop_map(Some),
        Just(Some(format!("Bearer {t}"))),
        Just(Some(t.clone())),
        "[ -~]{0,6}".prop_map(move |x| Some(format!("Bearer {t}{x}"))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_auth.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn write_authorization(
        (token, header) in token_strategy().prop_flat_map(|t| (Just(t.clone()), header_strategy(t)))
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let (status, rows) = rt.block_on(run(token.clone(), header.clone()));
        let configured = token.as_deref().filter(|t| !t.is_empty());
        match configured {
            None => {
                prop_assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
                prop_assert_eq!(rows, 0);
            }
            Some(t) if header.as_deref() == Some(format!("Bearer {t}").as_str()) => {
                prop_assert_eq!(status, StatusCode::CREATED);
                prop_assert_eq!(rows, 1);
            }
            Some(_) => {
                prop_assert_eq!(status, StatusCode::UNAUTHORIZED);
                prop_assert_eq!(rows, 0);
            }
        }
    }
}
