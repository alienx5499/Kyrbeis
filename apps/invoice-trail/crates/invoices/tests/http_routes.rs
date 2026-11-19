//! Route, mapping and error-code tests of the Ledger_Adapter (I5.3, I8.1, I8.3).
use crate::http_support::Reply;
use crate::http_support::common::*;
use invoices::adapters::http_port::HttpPort;
use invoices::app::port::{DigestOutcome, Port, PortError, Stored};
use invoices::app::token::Token;
use serde_json::json;

// proves I8.1
#[tokio::test]
async fn create_ledger_posts_name_with_bearer_and_returns_id() {
    let srv = start(vec![s(
        "POST",
        "/ledgers",
        Reply::created(json!({"id": "led-9"})),
    )]);
    let p = HttpPort::new(&srv.base_url, Some(Token::new(TOKEN)), None);
    let id = p
        .create_ledger("invoice-trail-27aaapz1234a1z5")
        .await
        .unwrap();
    assert_eq!(id, "led-9");
    let posts = srv.posts();
    assert_eq!(posts.len(), 1);
    assert_eq!(
        posts[0].body.as_ref().unwrap()["name"],
        "invoice-trail-27aaapz1234a1z5"
    );
    assert_eq!(
        posts[0].authorization.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
}

// proves I8.1
#[tokio::test]
async fn create_table_posts_to_ledger_and_table_exists_is_success() {
    let path = format!("/ledgers/{L}/tables");
    let srv = start(vec![s("POST", &path, Reply::error(409, "table_exists"))]);
    port(&srv.base_url)
        .create_table(L, "invoices")
        .await
        .unwrap();
    let posts = srv.posts();
    assert_eq!(posts[0].path, path);
    assert_eq!(posts[0].body.as_ref().unwrap()["name"], "invoices");
}

#[tokio::test]
async fn create_table_other_codes_are_rejected_with_the_code() {
    let path = format!("/ledgers/{L}/tables");
    let srv = start(vec![s(
        "POST",
        &path,
        Reply::error(400, "invalid_table_name"),
    )]);
    let e = port(&srv.base_url)
        .create_table(L, "Bad Name")
        .await
        .unwrap_err();
    assert_eq!(e, PortError::Rejected("invalid_table_name".into()));
}

#[tokio::test]
async fn read_returns_version_seq_and_data_and_404_is_none() {
    let body = json!({"version": 2, "seq": 7, "canonical": {"data": {"kind": "invoice"}}});
    let srv = start(vec![s("GET", &doc_path(), Reply::ok(body))]);
    let p = port(&srv.base_url);
    let got = p.read(T, ID).await.unwrap();
    assert_eq!(
        got,
        Some(Stored {
            version: 2,
            seq: 7,
            data: json!({"kind": "invoice"})
        })
    );
    let other = "0a1b2c3d-0000-4000-8000-000000009999";
    assert_eq!(
        p.read(T, other).await.unwrap_err(),
        PortError::Rejected("unscripted".into()),
        "a 500 is an error, never None"
    );
}

#[tokio::test]
async fn read_404_maps_to_none() {
    let srv = start(vec![s(
        "GET",
        &doc_path(),
        Reply::error(404, "unknown_document"),
    )]);
    assert_eq!(port(&srv.base_url).read(T, ID).await.unwrap(), None);
}

// proves I8.1
#[tokio::test]
async fn commit_sends_one_block_with_all_writes() {
    let srv = start(vec![block_ok()]);
    let writes = vec![put(T, ID, None), put("index", "idx-1", Some(3))];
    port(&srv.base_url).commit(writes).await.unwrap();
    assert_eq!(srv.posts().len(), 1, "one POST for one block");
    let posts = srv.posts();
    assert_eq!(posts[0].path, blocks_path());
    assert_eq!(
        posts[0].authorization.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
    let w = srv.block_writes();
    assert_eq!(w.len(), 2);
    assert_eq!(
        (w[0]["table"].as_str(), w[0]["document_id"].as_str()),
        (Some(T), Some(ID))
    );
    assert_eq!(w[0]["op"], "put");
    assert_eq!(w[0]["data"], json!({"kind": "invoice", "status": "issued"}));
    assert_eq!(w[0]["actor"], "editor-one");
    assert_eq!(w[0]["reason"], "fix the buyer name");
    assert!(
        w[0].get("expected_version").is_none(),
        "create has no expected_version"
    );
    assert_eq!(w[1]["expected_version"], 3);
}

// proves I5.3
#[tokio::test]
async fn no_delete_op_sent() {
    let srv = start(vec![block_ok()]);
    let p = port(&srv.base_url);
    p.commit(vec![put(T, ID, None)]).await.unwrap();
    p.commit(vec![put(T, ID, Some(0)), put("index", "i", Some(1))])
        .await
        .unwrap();
    let w = srv.block_writes();
    assert_eq!(w.len(), 3);
    assert!(w.iter().all(|x| x["op"] == "put"), "every write is a put");
    assert!(
        srv.requests().iter().all(|r| r.method != "DELETE"),
        "no DELETE request"
    );
}

// proves I8.3
#[tokio::test]
async fn version_conflict_maps_to_conflict_and_other_codes_to_rejected() {
    let srv = start(vec![s(
        "POST",
        &blocks_path(),
        Reply::error(409, "version_conflict"),
    )]);
    let e = port(&srv.base_url)
        .commit(vec![put(T, ID, Some(1))])
        .await
        .unwrap_err();
    assert_eq!(e, PortError::Conflict);
    let srv = start(vec![s(
        "POST",
        &blocks_path(),
        Reply::error(400, "invalid_reason"),
    )]);
    let e = port(&srv.base_url)
        .commit(vec![put(T, ID, None)])
        .await
        .unwrap_err();
    assert_eq!(e, PortError::Rejected("invalid_reason".into()));
}

#[tokio::test]
async fn history_reads_every_revision_oldest_first() {
    let rev = |v: u64, seq: u64| {
        json!({"seq": seq, "table": T, "document_id": ID, "version": v, "deleted": false,
               "superseded": v == 0, "leaf_hash": format!("{v:064x}"),
               "canonical": {"data": {"v": v}, "meta": {"actor": "a"}}})
    };
    let path = format!("{}/history", doc_path());
    let srv = start(vec![s(
        "GET",
        &path,
        Reply::ok(json!([rev(0, 4), rev(1, 9)])),
    )]);
    let h = port(&srv.base_url).history(T, ID).await.unwrap();
    assert_eq!(h.len(), 2);
    assert_eq!((h[0].version, h[0].seq), (0, 4));
    assert_eq!((h[1].version, h[1].seq), (1, 9));
    assert_eq!(h[1].leaf_hash, format!("{:064x}", 1));
    assert_eq!(h[1].canonical["data"], json!({"v": 1}));
}

#[tokio::test]
async fn digests_lists_with_get_and_issues_with_post() {
    let path = format!("/ledgers/{L}/digests");
    let list = json!([{"id": DIGEST, "tip_seq": 9, "tree_size": 10,
                       "root": "ab".repeat(32), "issued_at": "2026-01-01T00:00:00Z"}]);
    let srv = start(vec![
        s("GET", &path, Reply::ok(list)),
        s("POST", &path, Reply::created(json!({"id": "dg-2"}))),
    ]);
    let p = port(&srv.base_url);
    let d = p.digests().await.unwrap();
    assert_eq!(
        (d[0].id.as_str(), d[0].tip_seq, d[0].tree_size),
        (DIGEST, 9, 10)
    );
    assert_eq!(d[0].root, "ab".repeat(32));
    assert_eq!(p.issue_digest().await, Ok(DigestOutcome::Issued));
    let r = srv.requests();
    assert_eq!(
        (r[0].method.as_str(), r[1].method.as_str()),
        ("GET", "POST")
    );
    assert_eq!(r[0].authorization, None);
    assert_eq!(
        r[1].authorization.as_deref(),
        Some(format!("Bearer {TOKEN}").as_str())
    );
}

#[tokio::test]
async fn inclusion_sends_seq_and_digest_as_query() {
    let path = format!("/ledgers/{L}/proofs/inclusion");
    let body = json!({"leaf_index": 4, "tree_size": 10, "leaf_hash": "cd".repeat(32),
                      "path": ["11".repeat(32), "22".repeat(32)]});
    let srv = start(vec![s("GET", &path, Reply::ok(body))]);
    let v = port(&srv.base_url).inclusion(4, DIGEST).await.unwrap();
    assert_eq!(
        (v.tree_size, v.leaf_hash.as_str()),
        (10, "cd".repeat(32).as_str())
    );
    assert_eq!(v.path, vec!["11".repeat(32), "22".repeat(32)]);
    let q = srv.requests()[0].query.clone().unwrap();
    let mut parts: Vec<&str> = q.split('&').collect();
    parts.sort();
    assert_eq!(parts, vec!["digest=dg-1", "seq=4"]);
}

#[tokio::test]
async fn anchor_reports_state_and_404_is_none() {
    let path = format!("/ledgers/{L}/anchors/{DIGEST}");
    let confirmed = json!({"digest_id": DIGEST, "state": "confirmed", "bitcoin_height": 880000,
                           "bitcoin_block_hash": "00".repeat(32), "proof_hex": "beef"});
    let srv = start(vec![s("GET", &path, Reply::ok(confirmed))]);
    let p = port(&srv.base_url);
    let a = p.anchor(DIGEST).await.unwrap().unwrap();
    assert_eq!(
        (a.state.as_str(), a.bitcoin_height),
        ("confirmed", Some(880000))
    );
    assert_eq!(a.proof_hex.as_deref(), Some("beef"));
    assert!(
        p.anchor("dg-none").await.is_err(),
        "a 500 is an error, never None"
    );
}

#[tokio::test]
async fn anchor_404_maps_to_none_and_pending_has_no_confirmation() {
    let p404 = format!("/ledgers/{L}/anchors/{DIGEST}");
    let srv = start(vec![s("GET", &p404, Reply::error(404, "unknown_anchor"))]);
    assert_eq!(port(&srv.base_url).anchor(DIGEST).await.unwrap(), None);
    let pending = json!({"digest_id": "dg-3", "state": "pending"});
    let srv = start(vec![s(
        "GET",
        &format!("/ledgers/{L}/anchors/dg-3"),
        Reply::ok(pending),
    )]);
    let a = port(&srv.base_url).anchor("dg-3").await.unwrap().unwrap();
    assert_eq!(
        (a.state.as_str(), a.bitcoin_height, a.proof_hex),
        ("pending", None, None)
    );
}
