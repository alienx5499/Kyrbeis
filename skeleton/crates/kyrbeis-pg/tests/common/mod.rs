#![allow(dead_code)]
//! Shared helpers for the `kyrbeis-pg` test binaries (PGJ-17.2, PGJ-17.3).
//!
//! `test_pool` skips when `DATABASE_URL` is unset, `fresh_ledger` gives every
//! test its own ledger id, and the generators build `DocumentWrite` data.

use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, Version, WriteOp,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "../../../../test-support/require_db.rs"]
pub mod require_db;

/// Tables the generators write to. Tests create them in each fresh ledger.
pub const TABLES: [&str; 2] = ["invoices", "notes"];

/// Connects and migrates, or returns `None` after printing a skip notice.
/// Start every database test with
/// `let Some(pool) = test_pool().await else { return };`.
pub async fn test_pool() -> Option<PgPool> {
    if !require_db::env_database_configured(&["DATABASE_URL"]) {
        return None;
    }
    let pool = kyrbeis_pg::connect(&require_db::database_url())
        .await
        .expect("connect to test database");
    kyrbeis_pg::migrate(&pool)
        .await
        .expect("migrate test database");
    Some(pool)
}

static COUNTER: AtomicU64 = AtomicU64::new(0);
static START: OnceLock<u128> = OnceLock::new();

/// A ledger id unique across parallel tests and repeat runs: process-wide
/// counter, process id and process start timestamp. Tests never truncate.
pub fn fresh_ledger() -> LedgerId {
    let start = *START.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    });
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    LedgerId::new(format!("pgtest-{}-{start}-{n}", std::process::id()))
}

/// A document id in the shape the other suites use.
pub fn doc_id(n: u64) -> DocumentId {
    DocumentId::new(&format!("00000000-0000-4000-8000-{n:012}")).expect("valid document id")
}

pub fn table(name: &str) -> TableName {
    TableName::new(name).expect("valid table name")
}

pub fn meta(at: &str) -> RevisionMeta {
    RevisionMeta {
        actor: "tester".to_string(),
        reason: None,
        at: at.to_string(),
    }
}

/// A put of a fresh document (no expected version).
pub fn put_new(table_name: &str, n: u64) -> DocumentWrite {
    DocumentWrite {
        table: table(table_name),
        document_id: doc_id(n),
        expected_version: None,
        op: WriteOp::Put {
            data: json!({ "n": n }),
        },
        meta: meta("2026-01-01T00:00:00Z"),
    }
}

// ---- proptest generators -------------------------------------------------

fn arb_data() -> impl Strategy<Value = Value> {
    (0i64..1_000_000, "[a-z]{0,8}")
        .prop_map(|(amount, note)| json!({ "amount": amount, "note": note }))
}

fn arb_meta() -> impl Strategy<Value = RevisionMeta> {
    (
        prop::sample::select(vec!["alice", "bob", "agent"]),
        prop::option::of("[a-z ]{1,12}"),
        prop::sample::select(vec![
            "2026-01-01T00:00:00Z",
            "2026-03-15T10:30:00Z",
            "2026-12-31T23:59:59Z",
        ]),
    )
        .prop_map(|(actor, reason, at)| RevisionMeta {
            actor: actor.to_string(),
            reason,
            at: at.to_string(),
        })
}

/// One write against a small pool of documents in `TABLES`. Expected versions
/// are sometimes wrong and deletes may hit missing documents, so sequences
/// mix valid and invalid blocks.
pub fn arb_write() -> impl Strategy<Value = DocumentWrite> {
    (
        prop::sample::select(TABLES.to_vec()),
        0u64..4,
        prop::option::of(0u64..4),
        prop::option::weighted(0.8, arb_data()),
        arb_meta(),
    )
        .prop_map(|(t, doc, expected, data, meta)| DocumentWrite {
            table: table(t),
            document_id: doc_id(doc),
            expected_version: expected.map(Version),
            op: match data {
                Some(data) => WriteOp::Put { data },
                None => WriteOp::Delete,
            },
            meta,
        })
}

/// One block of 1 to 4 writes.
pub fn arb_block() -> impl Strategy<Value = Vec<DocumentWrite>> {
    prop::collection::vec(arb_write(), 1..=4)
}

/// A sequence of up to `max_blocks` blocks.
pub fn arb_blocks(max_blocks: usize) -> impl Strategy<Value = Vec<Vec<DocumentWrite>>> {
    prop::collection::vec(arb_block(), 1..=max_blocks)
}

// ---- anchor helpers -----------------------------------------------------

/// Inserts a ledger and one digest row so an anchor may reference them.
/// Returns `(ledger_id, digest_id)`; the digest id is a valid UUID (ANC-16.7).
pub async fn seed_digest(pool: &PgPool) -> (LedgerId, kyrbeis_ledger::domain::journal::DigestId) {
    let ledger = fresh_ledger();
    let start = START.get().copied().unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let digest_id = format!(
        "{:08x}-{:04x}-4000-8000-{:012x}",
        start as u32,
        std::process::id() & 0xffff,
        n
    );
    sqlx::query("INSERT INTO ledgers (id) VALUES ($1)")
        .bind(ledger.as_str())
        .execute(pool)
        .await
        .expect("ledger");
    sqlx::query(
        "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
         VALUES ($1, $2, 0, 1, $3, '2026-01-01T00:00:00Z')",
    )
    .bind(&digest_id)
    .bind(ledger.as_str())
    .bind(vec![7u8; 32])
    .execute(pool)
    .await
    .expect("digest");
    (
        ledger,
        kyrbeis_ledger::domain::journal::DigestId::new(digest_id),
    )
}
