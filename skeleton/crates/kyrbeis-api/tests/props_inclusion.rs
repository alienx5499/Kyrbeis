// Property 7: served inclusion proofs verify.
// proves API-2.6
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use kyrbeis_ledger::{InclusionProof, verify_inclusion};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer placeholder-write-token");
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

fn unhex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

/// Writes `total` revisions in blocks of `per_block`, digests, then checks
/// every served proof and the out-of-range responses.
async fn run(total: usize, per_block: usize, past: u64) -> Result<(), String> {
    let app = router(
        Arc::new(MemoryWiring::new()),
        &HttpConfig {
            token: Some("placeholder-write-token".into()),
            cors_origins: vec![],
            trusted_proxy: false,
            sandbox_proxy_key: None,
        },
    );
    let (_, v) = call(
        &app,
        Method::POST,
        "/ledgers",
        Some(json!({"name": "books"})),
    )
    .await;
    let l = v["id"].as_str().unwrap().to_string();
    call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/tables"),
        Some(json!({"name": "invoices"})),
    )
    .await;
    let writes: Vec<Value> = (0..total)
        .map(|n| {
            json!({"table": "invoices", "document_id": uuid::Uuid::new_v4().to_string(),
                "op": "put", "data": {"n": n}, "actor": "tester", "reason": "r"})
        })
        .collect();
    for chunk in writes.chunks(per_block) {
        let (s, _) = call(
            &app,
            Method::POST,
            &format!("/ledgers/{l}/blocks"),
            Some(json!({"writes": chunk})),
        )
        .await;
        if s != StatusCode::CREATED {
            return Err(format!("block write returned {s}"));
        }
    }
    let (_, d) = call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    let digest = d["id"].as_str().unwrap().to_string();
    let (_, list) = call(&app, Method::GET, &format!("/ledgers/{l}/digests"), None).await;
    let row = &list.as_array().unwrap()[0];
    let root = unhex(row["root"].as_str().unwrap());
    let size = row["tree_size"].as_u64().unwrap();
    if size != total as u64 {
        return Err(format!("tree_size {size} != {total}"));
    }
    for seq in 0..size {
        let uri = format!("/ledgers/{l}/proofs/inclusion?seq={seq}&digest={digest}");
        let (s, p) = call(&app, Method::GET, &uri, None).await;
        if s != StatusCode::OK {
            return Err(format!("seq {seq} returned {s}"));
        }
        let proof = InclusionProof {
            leaf_index: p["leaf_index"].as_u64().unwrap(),
            tree_size: p["tree_size"].as_u64().unwrap(),
            path: p["path"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| unhex(h.as_str().unwrap()))
                .collect(),
        };
        if !verify_inclusion(&unhex(p["leaf_hash"].as_str().unwrap()), &proof, &root) {
            return Err(format!("proof for seq {seq} does not verify"));
        }
    }
    let uri = format!(
        "/ledgers/{l}/proofs/inclusion?seq={}&digest={digest}",
        size + past
    );
    let (s, _) = call(&app, Method::GET, &uri, None).await;
    if s != StatusCode::BAD_REQUEST {
        return Err(format!("seq at or above tree_size returned {s}"));
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_inclusion.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn served_inclusion_proofs_verify(total in 1usize..24, per_block in 1usize..6, past in 0u64..4) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let r = rt.block_on(run(total, per_block, past));
        prop_assert!(r.is_ok(), "{:?}", r);
    }
}
