// proves H2.4: the `head` tool is one call to the head route.
use crate::tools::{TOKEN, fact, ledger, serve, tools};
use kyrbeis_mcp::tools::HeadParams;
use rmcp::handler::server::wrapper::Parameters;
use serde_json::{Value, json};

const DOC: &str = "00000000-0000-4000-8000-000000000009";

#[tokio::test]
async fn head_tool_returns_the_newest_revision_at_a_digest() {
    let url = serve().await;
    let l = ledger(&url).await;
    let t = tools(&url, Some(TOKEN));
    t.record_fact(Parameters(fact(&l, DOC, 1)))
        .await
        .expect("record");
    let resp = reqwest::Client::new()
        .post(format!("{url}/ledgers/{l}/digests"))
        .bearer_auth(TOKEN)
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    let digest = resp.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let params = |digest_id: &str| HeadParams {
        ledger: l.clone(),
        table: "invoices".into(),
        document_id: DOC.into(),
        digest_id: digest_id.to_string(),
    };
    let out = t.head(Parameters(params(&digest))).await.expect("head");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["seq"], 0);
    assert!(v["inclusion"]["path"].is_array());
    let err = t
        .head(Parameters(params("nope")))
        .await
        .expect_err("unknown digest");
    assert_eq!(err, "unknown_digest: the digest does not exist");
}
