// Example tests for POST /sandbox. The Postgres tests skip with a printed
// notice unless DATABASE_URL and KYRBEIS_SANDBOX_DATABASE_URL are both set.
// proves S1.4, S8.3
#[path = "sandbox/counting.rs"]
mod counting;
#[path = "sandbox/limits.rs"]
mod limits;
use crate::support::sandbox_rig::{database_url, new_sandbox, rig, sqlstate, visit};
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::backend::{LoopPasses, SandboxOps};
use kyrbeis_api::clock::SystemClock;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::ids::UuidIds;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use kyrbeis_ledger::IdGenerator;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_pg::sandbox::{
    PgSandboxRegistry, PgTamperer, SandboxDigests, SandboxJournal, connect_sandbox_schema,
};
use kyrbeis_sandbox::app::{Tamperer, create_sandbox};
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_sandbox::domain::notice::NOTICE;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const A2: &str = "00000000-0000-4000-8000-0000000000a2";

#[tokio::test]
async fn sandbox_disabled_without_config() {
    let wiring = Arc::new(MemoryWiring::new());
    let app = router(wiring.clone(), &HttpConfig::default());
    // Public route: no token configured and none sent.
    for _ in 0..7 {
        let req = Request::builder()
            .method(Method::POST)
            .uri("/sandbox")
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["error"], "sandbox_disabled");
    }
    assert!(!wiring.sandbox_enabled());
    assert!(wiring.ledger_ids().await.unwrap().is_empty());
}

// proves S1.1, S1.2, S1.4, S2.1, S3.1, S3.2
#[tokio::test]
async fn sandbox_tamper_is_detected() {
    let Some(rig) = rig().await else { return };
    let (status, body) = visit(&rig.app, Method::POST, "/sandbox").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body.as_object().unwrap().len(), 2);
    assert_eq!(body["notice"], NOTICE);
    let id = body["sandbox_ledger_id"].as_str().unwrap().to_string();
    assert!(id.starts_with("sandbox-"));
    let (status, report) = visit(&rig.app, Method::GET, &format!("/ledgers/{id}/verify")).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["clean"], false);
    let findings = report["findings"].as_array().unwrap();
    let altered = findings
        .iter()
        .find(|f| f["kind"] == "revision_altered")
        .expect("revision_altered finding");
    assert_eq!(altered["seq"], 1);
    assert_eq!(altered["table"], "payments");
    assert_eq!(altered["document_id"], A2);
    assert_eq!(altered["version"], 0);
    assert!(findings.iter().any(|f| f["kind"] == "digest_mismatch"));
    // The read routes serve the sandbox id; an id in neither schema is unknown.
    let (status, digests) = visit(&rig.app, Method::GET, &format!("/ledgers/{id}/digests")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(digests.as_array().unwrap().len(), 1);
    let doc = format!("/ledgers/{id}/documents/payments/{A2}");
    assert_eq!(visit(&rig.app, Method::GET, &doc).await.0, StatusCode::OK);
    let (status, err) = visit(&rig.app, Method::GET, "/ledgers/sandbox-nope/verify").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["error"], "unknown_ledger");
}

/// Records the ledger id `create_sandbox` asks for.
struct RecordingIds(Mutex<Option<LedgerId>>);

impl IdGenerator for RecordingIds {
    fn ledger_id(&self) -> LedgerId {
        let id = UuidIds.ledger_id();
        *self.0.lock().unwrap() = Some(id.clone());
        id
    }
    fn digest_id(&self) -> DigestId {
        UuidIds.digest_id()
    }
}

/// Runs the real Tamper_Update against a ledger that is not the new one.
struct WrongTarget(PgTamperer);

impl Tamperer for WrongTarget {
    async fn alter_demo_revision(&self, _: &LedgerId) -> Result<u64, SandboxError> {
        let other = LedgerId::new("sandbox-matches-no-row".to_string());
        self.0.alter_demo_revision(&other).await
    }
}

// proves S2.5
#[tokio::test]
async fn tamper_matching_no_row_deletes_the_sandbox() {
    let Some(rig) = rig().await else { return };
    let pool = connect_sandbox_schema(&database_url())
        .await
        .expect("schema pool");
    let ids = RecordingIds(Mutex::new(None));
    let tamper = WrongTarget(PgTamperer::new(rig.tamper_pool.clone()));
    let result = create_sandbox(
        &SandboxJournal::new(pool.clone()),
        &SandboxDigests::new(pool.clone()),
        &ids,
        &SystemClock,
        &PgSandboxRegistry::new(pool.clone()),
        &tamper,
    )
    .await;
    assert_eq!(result.unwrap_err(), SandboxError::TamperMismatch);
    let id = ids.0.lock().unwrap().clone().expect("an id was asked for");
    let queries = [
        "SELECT count(*) FROM sandbox.ledgers WHERE id = $1",
        "SELECT count(*) FROM sandbox.revisions WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.digests WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.sandboxes WHERE ledger_id = $1",
    ];
    for sql in queries {
        let n: i64 = sqlx::query_scalar(sql)
            .bind(id.as_str())
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(n, 0, "{sql}");
    }
}

// proves S4.3
#[tokio::test]
async fn sandbox_cannot_touch_real_ledgers() {
    let Some(rig) = rig().await else { return };
    let tables: Vec<String> =
        sqlx::query_scalar("SELECT tablename FROM pg_tables WHERE schemaname = 'public'")
            .fetch_all(&rig.pool)
            .await
            .unwrap();
    assert!(tables.len() >= 7, "real tables: {tables:?}");
    for t in &tables {
        let col: String = sqlx::query_scalar(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = $1 ORDER BY ordinal_position LIMIT 1",
        )
        .bind(t)
        .fetch_one(&rig.pool)
        .await
        .unwrap();
        let statements = [
            format!("SELECT count(*) FROM public.\"{t}\""),
            format!("UPDATE public.\"{t}\" SET \"{col}\" = \"{col}\""),
            format!("DELETE FROM public.\"{t}\""),
        ];
        for sql in statements {
            let result = sqlx::query(sqlx::AssertSqlSafe(sql.clone()))
                .execute(&rig.tamper_pool)
                .await;
            assert_eq!(sqlstate(result).as_deref(), Some("42501"), "{sql}");
        }
    }
    // Inside the sandbox schema the role has exactly the Tamper_Update rights.
    let id = new_sandbox(&rig.app).await;
    let delete = sqlx::query("DELETE FROM sandbox.revisions WHERE ledger_id = $1")
        .bind(&id)
        .execute(&rig.tamper_pool)
        .await;
    assert_eq!(sqlstate(delete).as_deref(), Some("42501"));
    let leaf =
        sqlx::query("UPDATE sandbox.revisions SET leaf_hash = leaf_hash WHERE ledger_id = $1")
            .bind(&id)
            .execute(&rig.tamper_pool)
            .await;
    assert_eq!(sqlstate(leaf).as_deref(), Some("42501"));
    let bytes = sqlx::query(
        "UPDATE sandbox.revisions SET canonical_bytes = canonical_bytes WHERE ledger_id = $1",
    )
    .bind(&id)
    .execute(&rig.tamper_pool)
    .await
    .expect("canonical_bytes update is allowed");
    assert_eq!(bytes.rows_affected(), 12);
}

// proves S3.3, S5.1, S5.2, S5.4
#[tokio::test]
async fn sandbox_is_never_anchored() {
    let Some(rig) = rig().await else { return };
    let id = new_sandbox(&rig.app).await;
    let sandbox_digests =
        sqlx::query_scalar::<_, String>("SELECT id FROM sandbox.digests WHERE ledger_id = $1")
            .bind(&id)
            .fetch_all(&rig.pool)
            .await
            .unwrap();
    assert_eq!(sandbox_digests.len(), 1);
    // No global digest or anchor pass here: other tests corrupt real rows on
    // purpose and own their outbox rows. The sandbox must leave no trace in
    // the real digest, outbox and anchor tables, which is what those passes read.
    let real_digest: i64 = sqlx::query_scalar("SELECT count(*) FROM public.digests WHERE id = $1")
        .bind(&sandbox_digests[0])
        .fetch_one(&rig.pool)
        .await
        .unwrap();
    assert_eq!(real_digest, 0);
    for table in ["anchors", "outbox"] {
        let sql = format!("SELECT count(*) FROM public.{table} WHERE ledger_id = $1");
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.clone()))
            .bind(&id)
            .fetch_one(&rig.pool)
            .await
            .unwrap();
        assert_eq!(n, 0, "{table}");
    }
    let catalog = rig.backend.ledger_ids().await.unwrap();
    assert!(!catalog.iter().any(|l| l.as_str() == id));
    let missing: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables \
         WHERE table_schema = 'sandbox' AND table_name IN ('anchors', 'outbox')",
    )
    .fetch_one(&rig.pool)
    .await
    .unwrap();
    assert_eq!(missing, 0);
    // The anchors route answers unknown_anchor for a sandbox digest.
    let uri = format!("/ledgers/{id}/anchors/{}", sandbox_digests[0]);
    let (status, err) = visit(&rig.app, Method::GET, &uri).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(err["error"], "unknown_anchor");
}
