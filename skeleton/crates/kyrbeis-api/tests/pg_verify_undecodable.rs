// proves T14.1: over HTTP, a stored row that cannot be decoded is a named finding,
// not a 500 `internal` (the verify route used to read the whole journal strictly).
use crate::pg_flow::{call, ledger, put, rig};
use crate::support::tamper::{purge, tamper};
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn verify_names_an_undecodable_row_over_http() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let id = uuid::Uuid::new_v4().to_string();
    let blocks = format!("/ledgers/{l}/blocks");
    call(&rig.app, Method::POST, &blocks, Some(put(&id, 1, None))).await;
    let digests = format!("/ledgers/{l}/digests");
    call(&rig.app, Method::POST, &digests, Some(json!({}))).await;
    let ledger_id = l.clone();
    tamper(&rig.pool, async |conn| {
        let sql =
            "UPDATE revisions SET document_id = 'NOT-A-UUID' WHERE ledger_id = $1 AND seq = 0";
        sqlx::query(sql)
            .bind(&ledger_id)
            .execute(&mut *conn)
            .await
            .expect("bad id");
    })
    .await;
    let (status, report) = call(&rig.app, Method::GET, &format!("/ledgers/{l}/verify"), None).await;
    purge(&rig.pool, &l).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    let findings = report["findings"].as_array().expect("findings");
    let named = findings
        .iter()
        .find(|f| f["kind"] == "revision_undecodable");
    let named = named.unwrap_or_else(|| panic!("no revision_undecodable in {findings:?}"));
    assert_eq!(named["seq"], 0);
}

// Proofs need only leaf hashes: a row whose other columns cannot be decoded
// does not stop an inclusion proof (verify reports that row instead).
#[tokio::test]
async fn inclusion_proof_reads_only_leaf_hashes() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let blocks = format!("/ledgers/{l}/blocks");
    for n in 0..2 {
        let id = uuid::Uuid::new_v4().to_string();
        call(&rig.app, Method::POST, &blocks, Some(put(&id, n, None))).await;
    }
    let digests = format!("/ledgers/{l}/digests");
    let (_, d) = call(&rig.app, Method::POST, &digests, Some(json!({}))).await;
    let digest = d["id"].as_str().expect("digest id").to_string();
    let ledger_id = l.clone();
    tamper(&rig.pool, async |conn| {
        let sql =
            "UPDATE revisions SET document_id = 'NOT-A-UUID' WHERE ledger_id = $1 AND seq = 0";
        sqlx::query(sql)
            .bind(&ledger_id)
            .execute(&mut *conn)
            .await
            .expect("bad id");
    })
    .await;
    let uri = format!("/ledgers/{l}/proofs/inclusion?seq=1&digest={digest}");
    let (status, proof) = call(&rig.app, Method::GET, &uri, None).await;
    purge(&rig.pool, &l).await;
    assert_eq!(status, StatusCode::OK, "{proof}");
    assert_eq!(proof["tree_size"], 2);
}
