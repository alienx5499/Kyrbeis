// proves PG-1.1, PG-1.2, PG-1.3, PG-1.4, NFR-1.1, NFR-1.2: the router over the
// real Postgres wiring. Skipped when DATABASE_URL is not set.
use crate::support::tamper::{purge, tamper};
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::compose;
use kyrbeis_api::config::Config;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::router::router;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const TOKEN: &str = "placeholder-write-token";

pub(crate) struct Rig {
    pub(crate) app: Router,
    pub(crate) pool: PgPool,
    _mirror: tempfile::TempDir,
}

/// Connects, migrates and wires the real backend, or prints a skip notice.
pub(crate) async fn rig() -> Option<Rig> {
    if std::env::var("DATABASE_URL").is_err() {
        println!("skipped: DATABASE_URL not set");
        return None;
    }
    let mirror = tempfile::tempdir().expect("mirror dir");
    let dir = mirror.path().to_string_lossy().to_string();
    let cfg = Config::from_lookup(|k| match k {
        "DATABASE_URL" => std::env::var("DATABASE_URL").ok(),
        "KYRBEIS_MIRROR_DIR" => Some(dir.clone()),
        _ => None,
    })
    .expect("config");
    let backend = compose::build(&cfg).await.expect("compose");
    let http = HttpConfig {
        token: Some(TOKEN.into()),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    let pool = kyrbeis_pg::connect(&crate::support::sandbox_rig::database_url())
        .await
        .expect("pool");
    Some(Rig {
        app: router(backend, &http),
        pool,
        _mirror: mirror,
    })
}

pub(crate) async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {TOKEN}"));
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

pub(crate) fn put(id: &str, n: u64, expected: Option<u64>) -> Value {
    let mut w = json!({"table": "invoices", "document_id": id, "op": "put",
        "data": {"n": n}, "actor": "tester", "reason": "r"});
    if let Some(e) = expected {
        w["expected_version"] = json!(e);
    }
    json!({"writes": [w]})
}

/// A new ledger with a unique name and an `invoices` table.
pub(crate) async fn ledger(app: &Router) -> String {
    let name = format!("pgflow-{}", uuid::Uuid::new_v4());
    let (s, v) = call(app, Method::POST, "/ledgers", Some(json!({"name": name}))).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let id = v["id"].as_str().expect("ledger id").to_string();
    let uri = format!("/ledgers/{id}/tables");
    let (s, v) = call(app, Method::POST, &uri, Some(json!({"name": "invoices"}))).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    id
}

#[tokio::test]
async fn history_flow_over_postgres() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let id = uuid::Uuid::new_v4().to_string();
    let w1 = call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        Some(put(&id, 1, None)),
    )
    .await;
    let w2 = call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        Some(put(&id, 2, Some(0))),
    )
    .await;
    let hist = call(
        &rig.app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}/history"),
        None,
    )
    .await;
    let cur = call(
        &rig.app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}"),
        None,
    )
    .await;
    let dig = call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    let digest = dig.1["id"].as_str().unwrap_or_default().to_string();
    let proof_uri = format!("/ledgers/{l}/proofs/inclusion?seq=1&digest={digest}");
    let proof = call(&rig.app, Method::GET, &proof_uri, None).await;
    purge(&rig.pool, &l).await;

    assert_eq!(
        (w1.0, w1.1["height"].clone()),
        (StatusCode::CREATED, json!(0))
    );
    assert_eq!(
        (w2.0, w2.1["height"].clone()),
        (StatusCode::CREATED, json!(1))
    );
    assert_eq!(hist.0, StatusCode::OK);
    let rows = hist.1.as_array().expect("array");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["superseded"], true);
    assert_eq!(rows[1]["superseded"], false);
    assert_eq!(cur.1["canonical"]["data"]["n"], 2);
    assert_eq!(dig.0, StatusCode::CREATED);
    assert_eq!(proof.0, StatusCode::OK, "{}", proof.1);
}

#[tokio::test]
async fn verify_is_clean_before_tampering() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let id = uuid::Uuid::new_v4().to_string();
    call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        Some(put(&id, 1, None)),
    )
    .await;
    let report = call(&rig.app, Method::GET, &format!("/ledgers/{l}/verify"), None).await;
    purge(&rig.pool, &l).await;
    assert_eq!(report.0, StatusCode::OK);
    assert_eq!(report.1["findings"], json!([]), "{}", report.1);
    assert_eq!(report.1["clean"], true);
}

#[tokio::test]
async fn verify_names_altered_revision_over_postgres() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let id = uuid::Uuid::new_v4().to_string();
    call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        Some(put(&id, 1, None)),
    )
    .await;
    call(
        &rig.app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    let ledger_id = l.clone();
    tamper(&rig.pool, async |conn| {
        let sql = "UPDATE revisions SET canonical_bytes = canonical_bytes || ' '::bytea \
                   WHERE ledger_id = $1 AND seq = 0";
        sqlx::query(sql)
            .bind(&ledger_id)
            .execute(&mut *conn)
            .await
            .expect("edit");
    })
    .await;
    let report = call(&rig.app, Method::GET, &format!("/ledgers/{l}/verify"), None).await;
    purge(&rig.pool, &l).await;

    assert_eq!(report.0, StatusCode::OK);
    assert_eq!(report.1["clean"], false, "{}", report.1);
    let findings = report.1["findings"].as_array().expect("findings");
    let altered = findings.iter().find(|f| f["kind"] == "revision_altered");
    let altered = altered.unwrap_or_else(|| panic!("no revision_altered in {findings:?}"));
    assert_eq!(altered["seq"], 0);
    assert_eq!(altered["table"], "invoices");
    assert_eq!(altered["document_id"], id.as_str());
    assert_eq!(altered["version"], 0);
}

// proves T6.1, T6.2: commits racing on one tip never answer 500; a loser gets
// 409 `version_conflict` and the journal keeps exactly the winners' blocks.
#[tokio::test]
async fn concurrent_commit_loser_gets_409() {
    let Some(rig) = rig().await else { return };
    let l = ledger(&rig.app).await;
    let mut tasks = Vec::new();
    for n in 0..8u64 {
        let app = rig.app.clone();
        let uri = format!("/ledgers/{l}/blocks");
        let body = put(&uuid::Uuid::new_v4().to_string(), n, None);
        tasks.push(tokio::spawn(async move {
            call(&app, Method::POST, &uri, Some(body)).await
        }));
    }
    let mut replies = Vec::new();
    for t in tasks {
        replies.push(t.await.expect("task"));
    }
    let report = call(&rig.app, Method::GET, &format!("/ledgers/{l}/verify"), None).await;
    purge(&rig.pool, &l).await;

    let created = replies
        .iter()
        .filter(|r| r.0 == StatusCode::CREATED)
        .count();
    let lost: Vec<_> = replies
        .iter()
        .filter(|r| r.0 != StatusCode::CREATED)
        .collect();
    assert!(created >= 1, "no commit won: {replies:?}");
    for (status, body) in &lost {
        assert_eq!(*status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["error"], "version_conflict", "{body}");
    }
    assert_eq!(report.1["clean"], true, "{}", report.1);
}
