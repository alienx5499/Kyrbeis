// proves API-1.3, MCP-1.1, MCP-1.2, MCP-1.3, MCP-1.4, MCP-1.5, MCP-1.6, MCP-1.7:
// the tools call the Router served on a loopback port, through the Api_Client.
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use kyrbeis_mcp::client::ApiClient;
use kyrbeis_mcp::config::Config;
use kyrbeis_mcp::tools::{
    DigestParams, HistoryParams, KyrbeisTools, ProveParams, RecordFactParams, VerifyParams,
};
use rmcp::handler::server::wrapper::Parameters;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) const TOKEN: &str = "placeholder-write-token";

/// Serves the Router over a memory wiring on `127.0.0.1:0`; returns its URL.
pub(crate) async fn serve() -> String {
    let cfg = HttpConfig {
        token: Some(TOKEN.into()),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    let app = router(Arc::new(MemoryWiring::new()), &cfg);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    url
}

fn config(url: &str, token: Option<&str>) -> Config {
    let mut env: HashMap<&str, String> = HashMap::new();
    env.insert("KYRBEIS_API_URL", url.to_string());
    if let Some(t) = token {
        env.insert("KYRBEIS_API_TOKEN", t.to_string());
    }
    Config::from_lookup(|k| env.get(k).cloned()).expect("config")
}

pub(crate) fn tools(url: &str, token: Option<&str>) -> KyrbeisTools {
    KyrbeisTools::new(ApiClient::new(&config(url, token)).expect("client"))
}

/// Creates a ledger and an `invoices` table directly with the write token.
pub(crate) async fn ledger(url: &str) -> String {
    let http = reqwest::Client::new();
    let resp = http
        .post(format!("{url}/ledgers"))
        .bearer_auth(TOKEN)
        .json(&json!({"name": "books"}))
        .send()
        .await
        .unwrap();
    let id = resp.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let resp = http
        .post(format!("{url}/ledgers/{id}/tables"))
        .bearer_auth(TOKEN)
        .json(&json!({"name": "invoices"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 201);
    id
}

pub(crate) fn fact(ledger: &str, doc: &str, n: u64) -> RecordFactParams {
    RecordFactParams {
        ledger: ledger.to_string(),
        table: "invoices".into(),
        document_id: doc.to_string(),
        data: json!({"n": n}),
        actor: "tester".into(),
        reason: Some("test".into()),
    }
}

async fn raw_get(url: &str, path: &str) -> (u16, Value) {
    let resp = reqwest::get(format!("{url}{path}")).await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json::<Value>().await.unwrap())
}

#[tokio::test]
async fn mcp_record_fact_then_verify() {
    let url = serve().await;
    let l = ledger(&url).await;
    let t = tools(&url, Some(TOKEN));
    let written = t
        .record_fact(Parameters(fact(
            &l,
            "00000000-0000-4000-8000-000000000001",
            1,
        )))
        .await
        .expect("record");
    assert!(written.contains("height 0"), "{written}");
    assert!(
        written.contains("00000000-0000-4000-8000-000000000001"),
        "{written}"
    );
    let history = t
        .history(Parameters(HistoryParams {
            ledger: l.clone(),
            table: "invoices".into(),
            document_id: "00000000-0000-4000-8000-000000000001".into(),
        }))
        .await
        .expect("history");
    let rows: Value = serde_json::from_str(&history).expect("history is JSON");
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(
        rows[0]["document_id"],
        "00000000-0000-4000-8000-000000000001"
    );
    let verified = t
        .verify(Parameters(VerifyParams { ledger: l.clone() }))
        .await
        .expect("verify");
    let (_, report) = raw_get(&url, &format!("/ledgers/{l}/verify")).await;
    assert_eq!(report["findings"].as_array().unwrap().len(), 0);
    assert!(verified.starts_with("clean"), "{verified}");
}

#[tokio::test]
async fn mcp_verify_reports_clean() {
    let url = serve().await;
    let l = ledger(&url).await;
    let t = tools(&url, Some(TOKEN));
    t.record_fact(Parameters(fact(
        &l,
        "00000000-0000-4000-8000-000000000002",
        1,
    )))
    .await
    .expect("record");
    let (_, report) = raw_get(&url, &format!("/ledgers/{l}/verify")).await;
    assert_eq!(
        report["clean"], true,
        "the loopback ledger must be clean: {report}"
    );
    let text = t
        .verify(Parameters(VerifyParams { ledger: l }))
        .await
        .expect("verify");
    assert!(text.starts_with("clean"), "{text}");
}

#[tokio::test]
async fn mcp_record_fact_without_token_fails() {
    let url = serve().await;
    let l = ledger(&url).await;
    let t = tools(&url, None);
    let err = t
        .record_fact(Parameters(fact(
            &l,
            "00000000-0000-4000-8000-000000000003",
            1,
        )))
        .await
        .expect_err("no token");
    assert!(err.contains("KYRBEIS_API_TOKEN"), "{err}");
    let (status, _) = raw_get(
        &url,
        &format!("/ledgers/{l}/documents/invoices/00000000-0000-4000-8000-000000000003"),
    )
    .await;
    assert_eq!(status, 404, "nothing may be written");
}

#[tokio::test]
async fn api_errors_surface_only_the_code_and_message() {
    let url = serve().await;
    let l = ledger(&url).await;
    let bad = tools(&url, Some("placeholder-wrong-token"));
    let err = bad
        .record_fact(Parameters(fact(
            &l,
            "00000000-0000-4000-8000-000000000004",
            1,
        )))
        .await
        .expect_err("401");
    assert_eq!(err, "unauthorized: a valid bearer token is required");
    assert!(!err.contains("placeholder-wrong-token"));
    let t = tools(&url, Some(TOKEN));
    let err = t
        .verify(Parameters(VerifyParams {
            ledger: "nope".into(),
        }))
        .await
        .expect_err("404");
    assert_eq!(err, "unknown_ledger: the ledger does not exist");
}

#[tokio::test]
async fn unreachable_api_gives_a_fixed_tool_error() {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    drop(l);
    let err = tools(&url, None)
        .verify(Parameters(VerifyParams { ledger: "x".into() }))
        .await;
    assert_eq!(
        err.expect_err("closed port"),
        "unreachable: the API could not be reached"
    );
}

#[tokio::test]
async fn digest_and_inclusion_proof_tools() {
    let url = serve().await;
    let l = ledger(&url).await;
    let t = tools(&url, Some(TOKEN));
    let none = t
        .get_digest(Parameters(DigestParams {
            ledger: l.clone(),
            digest_id: None,
        }))
        .await;
    assert!(none.is_err(), "no digest yet");
    t.record_fact(Parameters(fact(
        &l,
        "00000000-0000-4000-8000-000000000005",
        1,
    )))
    .await
    .expect("record");
    let resp = reqwest::Client::new()
        .post(format!("{url}/ledgers/{l}/digests"))
        .bearer_auth(TOKEN)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    let id = resp.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let newest = t
        .get_digest(Parameters(DigestParams {
            ledger: l.clone(),
            digest_id: None,
        }))
        .await;
    let newest: Value = serde_json::from_str(&newest.expect("digest")).unwrap();
    assert_eq!(newest["id"], id.as_str());
    let named = t
        .get_digest(Parameters(DigestParams {
            ledger: l.clone(),
            digest_id: Some(id.clone()),
        }))
        .await
        .expect("named digest");
    assert_eq!(
        serde_json::from_str::<Value>(&named).unwrap()["id"],
        id.as_str()
    );
    let proof = t
        .prove(Parameters(ProveParams {
            ledger: l.clone(),
            seq: 0,
            digest_id: id.clone(),
        }))
        .await
        .expect("proof");
    let (_, expected) = raw_get(
        &url,
        &format!("/ledgers/{l}/proofs/inclusion?seq=0&digest={id}"),
    )
    .await;
    assert_eq!(serde_json::from_str::<Value>(&proof).unwrap(), expected);
}
