//! `PgAnchorOutbox` cases (ANC-11.1, ANC-14.1). Database tests skip when
//! `DATABASE_URL` is unset (ANC-16.5). Digest ids are valid UUIDs (ANC-16.7).
mod common;
use common::{fresh_ledger, test_pool};
use kyrbeis_anchoring::app::ports::{AnchorOutbox, DigestWork};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_pg::PgAnchorOutbox;
use sqlx::PgPool;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn uuid_like() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    format!(
        "{:08x}-{:04x}-4000-8000-{:012x}",
        nanos as u32,
        std::process::id() & 0xffff,
        n
    )
}

async fn seed_ledger(pool: &PgPool) -> LedgerId {
    let ledger = fresh_ledger();
    sqlx::query("INSERT INTO ledgers (id) VALUES ($1)")
        .bind(ledger.as_str())
        .execute(pool)
        .await
        .expect("ledger");
    ledger
}

/// Inserts a digest and its `DigestCreated` outbox row; returns the digest id.
async fn seed_digest(pool: &PgPool, ledger: &LedgerId, tree_size: i64, fill: u8) -> DigestId {
    let id = uuid_like();
    let issued = format!("2026-01-01T00:00:{tree_size:02}Z");
    sqlx::query(
        "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(ledger.as_str())
    .bind(tree_size - 1)
    .bind(tree_size)
    .bind(vec![fill; 32])
    .bind(&issued)
    .execute(pool)
    .await
    .expect("digest");
    sqlx::query(
        // The full DigestCreated shape the journal writes, so other outbox
        // readers sharing this database can still decode the row.
        "INSERT INTO outbox (ledger_id, kind, payload) VALUES ($1, 'DigestCreated', \
         jsonb_build_object('tip_seq', $2::bigint - 1, 'tree_size', $2::bigint, \
         'root', encode($3::bytea, 'hex'), 'issued_at', $4::text))",
    )
    .bind(ledger.as_str())
    .bind(tree_size)
    .bind(vec![fill; 32])
    .bind(&issued)
    .execute(pool)
    .await
    .expect("outbox");
    DigestId::new(id)
}

async fn work_for(outbox: &PgAnchorOutbox, ledger: &LedgerId) -> Vec<DigestWork> {
    outbox
        .poll(100_000)
        .await
        .expect("poll")
        .into_iter()
        .filter(|w| &w.ledger == ledger)
        .collect()
}

// proves ANC-11.1
#[tokio::test]
async fn poll_joins_the_right_ledger_and_digest() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let ledger = seed_ledger(&pool).await;
    let id = seed_digest(&pool, &ledger, 3, 9).await;
    let works = work_for(&PgAnchorOutbox::new(pool.clone()), &ledger).await;
    assert_eq!(works.len(), 1);
    let w = &works[0];
    assert_eq!(w.digest_id, id);
    assert_eq!(w.digest.tree_size, 3);
    assert_eq!(w.digest.tip_seq.0, 2);
    assert_eq!(w.digest.root, [9u8; 32]);
    assert_eq!(w.digest.issued_at, "2026-01-01T00:00:03Z");
}

// proves ANC-11.1
#[tokio::test]
async fn ledgers_with_the_same_tree_size_do_not_mix() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (a, b) = (seed_ledger(&pool).await, seed_ledger(&pool).await);
    let id_a = seed_digest(&pool, &a, 4, 1).await;
    let id_b = seed_digest(&pool, &b, 4, 2).await;
    let outbox = PgAnchorOutbox::new(pool.clone());
    let (wa, wb) = (work_for(&outbox, &a).await, work_for(&outbox, &b).await);
    assert_eq!((wa.len(), wb.len()), (1, 1));
    assert_eq!((&wa[0].digest_id, wa[0].digest.root), (&id_a, [1u8; 32]));
    assert_eq!((&wb[0].digest_id, wb[0].digest.root), (&id_b, [2u8; 32]));
}

// proves ANC-11.1
#[tokio::test]
async fn ack_hides_the_work_and_is_idempotent() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let ledger = seed_ledger(&pool).await;
    seed_digest(&pool, &ledger, 1, 5).await;
    seed_digest(&pool, &ledger, 2, 6).await;
    let outbox = PgAnchorOutbox::new(pool.clone());
    let works = work_for(&outbox, &ledger).await;
    assert_eq!(works.len(), 2);
    assert!(works[0].outbox_id < works[1].outbox_id);
    outbox.ack(works[0].outbox_id).await.expect("ack");
    outbox.ack(works[0].outbox_id).await.expect("repeat ack");
    let rest = work_for(&outbox, &ledger).await;
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].outbox_id, works[1].outbox_id);
}

// proves ANC-14.1
#[tokio::test]
async fn limit_bounds_the_result_and_zero_returns_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let ledger = seed_ledger(&pool).await;
    seed_digest(&pool, &ledger, 1, 5).await;
    seed_digest(&pool, &ledger, 2, 6).await;
    let outbox = PgAnchorOutbox::new(pool.clone());
    assert!(outbox.poll(1).await.expect("poll").len() <= 1);
    assert!(outbox.poll(0).await.expect("poll").is_empty());
}
