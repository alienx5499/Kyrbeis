//! Sandbox registry tests (S7.2, S1.5, S5.1). Skip without `DATABASE_URL`.
use crate::common::{fresh_ledger, test_pool};
use kyrbeis_ledger::DigestStore;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ledger::{CommitBlock, CreateTable, JournalStore, commit_block, create_table};
use kyrbeis_pg::sandbox::{PgSandboxRegistry, SandboxDigests, SandboxJournal};
use kyrbeis_sandbox::app::ports::SandboxRegistry;
use sqlx::PgPool;

/// Year 2096, far above any cutoff the purge test or the purge loop uses.
const FUTURE: u64 = 4_000_000_000;

async fn count(pool: &PgPool, sql: &str, id: &LedgerId) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_string()))
        .bind(id.as_str())
        .fetch_one(pool)
        .await
        .expect("count")
}

// proves S7.2: record, expired (oldest first, limited) and delete round trip.
#[tokio::test]
async fn record_expired_delete_round_trip() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let reg = PgSandboxRegistry::new(pool.clone());
    let (a, b, c) = (fresh_ledger(), fresh_ledger(), fresh_ledger());
    // Far-future times: no purge in a parallel test reaches these rows.
    reg.record(&b, FUTURE + 20).await.expect("record b");
    reg.record(&a, FUTURE + 10).await.expect("record a");
    reg.record(&c, FUTURE + 90).await.expect("record c");
    let got = reg.expired(FUTURE + 50, u32::MAX).await.expect("expired");
    let mine: Vec<_> = got.iter().filter(|l| [&a, &b, &c].contains(l)).collect();
    assert_eq!(mine, vec![&a, &b]);
    let one = reg.expired(FUTURE + 50, 1).await.expect("limited");
    assert_eq!(one.len(), 1);
    reg.delete(&a).await.expect("delete a");
    reg.delete(&b).await.expect("delete b");
    reg.delete(&c).await.expect("delete c");
    let after = reg.expired(FUTURE + 100, u32::MAX).await.expect("expired");
    assert!(![&a, &b, &c].iter().any(|l| after.contains(l)));
}

// proves S7.2, S1.5, S5.1: delete removes every row of a ledger written
// through the sandbox stores, and no outbox row is written.
#[tokio::test]
async fn delete_removes_all_rows_of_the_ledger() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let sb =
        kyrbeis_pg::sandbox::connect_sandbox_schema(&crate::common::require_db::database_url())
            .await
            .expect("connect");
    let journal = SandboxJournal::new(sb.clone());
    let digests = SandboxDigests::new(sb.clone());
    let reg = PgSandboxRegistry::new(pool.clone());
    let id = fresh_ledger();
    reg.record(&id, FUTURE).await.expect("record");
    journal.create_ledger(&id).await.expect("ledger");
    create_table(
        &journal,
        CreateTable {
            ledger: id.clone(),
            name: "payments".into(),
        },
    )
    .await
    .expect("table");
    let writes = vec![crate::common::put_new("payments", 1)];
    commit_block(
        &journal,
        CommitBlock {
            ledger: id.clone(),
            writes,
        },
    )
    .await
    .expect("block");
    let tip = journal.load_tip(&id).await.expect("tip");
    let digest = tip.issue_digest("2026-01-01T00:00:00Z").expect("digest");
    let digest_id = DigestId::new(format!(
        "00000000-0000-4000-8000-{:012}",
        std::process::id()
    ));
    digests
        .save(&id, &digest_id, &digest, &[])
        .await
        .expect("save");

    let tables = [
        "SELECT count(*) FROM sandbox.ledgers WHERE id = $1",
        "SELECT count(*) FROM sandbox.tables WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.blocks WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.revisions WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.digests WHERE ledger_id = $1",
        "SELECT count(*) FROM sandbox.sandboxes WHERE ledger_id = $1",
    ];
    for sql in tables {
        assert!(count(&pool, sql, &id).await >= 1, "{sql}");
    }
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM public.outbox WHERE ledger_id = $1",
            &id
        )
        .await,
        0
    );
    reg.delete(&id).await.expect("delete");
    for sql in tables {
        assert_eq!(count(&pool, sql, &id).await, 0, "{sql}");
    }
}
