//! Postgres adapters against the in-memory adapters (PGJ-18.1): the same fixed
//! command set through the same handlers must give the same results, the same
//! revisions, digests and tip, and the same stored events. Database tests skip
//! when `DATABASE_URL` is unset.
use crate::common::{doc_id, fresh_ledger, put_new, table, test_pool};
use crate::equivalence_support::*;
use kyrbeis_ledger::domain::journal::{DigestId, JournalEvent, LedgerId};
use kyrbeis_ledger::{
    AppError, CreateLedger, DigestStore, IdGenerator, IssueDigest, JournalStore, MemoryClock,
    MemoryDigestStore, MemoryJournalStore, commit_block, create_ledger, create_table, get_digest,
    get_document, get_history, issue_digest,
};
use kyrbeis_pg::__test_support::{decode_event, encode_event};
use kyrbeis_pg::{PgDigestStore, PgJournalStore};
use sqlx::{PgPool, Row};

/// Runs the fixed command set and records the outcome of every step as text.
/// It includes the two conflicts: a digest at a tree size already stored
/// (PGJ-13.2) and a block at a stale position (T6.1).
async fn script<S: JournalStore, D: DigestStore>(
    store: &S,
    digests: &D,
    ledger: &LedgerId,
) -> Vec<String> {
    let (clock, ids) = (MemoryClock::default(), ids(ledger));
    let mut out = Vec::new();
    let l = ledger.clone();
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![put_new("invoices", 1)])).await
    ));
    out.push(format!(
        "{:?}",
        create_ledger(store, &ids, CreateLedger { name: "x".into() }).await
    ));
    out.push(format!("{:?}", store.create_ledger(ledger).await));
    out.push(format!(
        "{:?}",
        create_table(store, tables(&l, "invoices")).await
    ));
    out.push(format!(
        "{:?}",
        create_table(store, tables(&l, "invoices")).await
    ));
    out.push(format!(
        "{:?}",
        create_table(store, tables(&l, "notes")).await
    ));
    out.push(format!(
        "{:?}",
        create_table(store, tables(&l, "Not A Table!")).await
    ));
    out.push(format!(
        "{:?}",
        commit_block(
            store,
            block(&l, vec![put_new("invoices", 1), put_new("notes", 2)])
        )
        .await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![put_new("invoices", 1)])).await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![put_new("missing", 3)])).await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![])).await
    ));
    out.push(format!(
        "{:?}",
        issue_digest(
            store,
            digests,
            &clock,
            &ids,
            IssueDigest { ledger: l.clone() }
        )
        .await
    ));
    out.push(format!(
        "{:?}",
        commit_block(
            store,
            block(&l, vec![update("invoices", 1, 0), update("notes", 2, 0)])
        )
        .await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![update("invoices", 1, 0)])).await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![delete("notes", 2, 1)])).await
    ));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&l, vec![update("notes", 2, 2)])).await
    ));
    out.push(format!(
        "{:?}",
        issue_digest(
            store,
            digests,
            &clock,
            &ids,
            IssueDigest { ledger: l.clone() }
        )
        .await
    ));
    out.push(format!(
        "{:?}",
        issue_digest(
            store,
            digests,
            &clock,
            &ids,
            IssueDigest { ledger: l.clone() }
        )
        .await
    ));
    out.push(format!("{:?}", stale_append(store, &l).await));
    out.push(format!("{:?}", store.revisions(ledger, 0..u64::MAX).await));
    out.push(format!("{:?}", store.revisions(ledger, 2..4).await));
    // An inverted window on purpose: both stores must return nothing.
    let (hi, lo) = (5u64, 2u64);
    out.push(format!("{:?}", store.revisions(ledger, hi..lo).await));
    out.push(format!("{:?}", store.revisions(ledger, 100..200).await));
    for n in [1, 2, 9] {
        let (t, d) = (table("invoices"), doc_id(n));
        out.push(format!("{:?}", get_history(store, ledger, &t, &d).await));
        out.push(format!("{:?}", get_document(store, ledger, &t, &d).await));
    }
    out.push(format!("{:?}", digests.list(ledger).await));
    out.push(format!(
        "{:?}",
        get_digest(digests, ledger, &ids.digest_id()).await
    ));
    out.push(format!(
        "{:?}",
        get_digest(
            digests,
            ledger,
            &DigestId::new(format!("{}-d1", ledger.as_str()))
        )
        .await
    ));
    out.push(format!("{:?}", store.load_tip(ledger).await));
    let other = LedgerId::new(format!("{}-other", ledger.as_str()));
    out.push(format!("{:?}", store.load_tip(&other).await));
    out.push(format!(
        "{:?}",
        commit_block(store, block(&other, vec![put_new("invoices", 1)])).await
    ));
    out.push(format!("{:?}", store.revisions(&other, 0..1).await));
    out
}

/// Every stored event of one ledger, in insert order, as (kind, event).
async fn pg_events(pool: &PgPool, ledger: &LedgerId) -> Vec<(String, JournalEvent)> {
    let rows = sqlx::query(
        "SELECT kind, payload::text AS payload FROM outbox WHERE ledger_id = $1 ORDER BY id",
    )
    .bind(ledger.as_str())
    .fetch_all(pool)
    .await
    .expect("read outbox");
    rows.iter()
        .map(|r| {
            let (kind, payload): (String, String) = (r.get("kind"), r.get("payload"));
            let event = decode_event(&kind, &payload).expect("decode stored event");
            (kind, event)
        })
        .collect()
}

fn with_kinds(events: Vec<JournalEvent>) -> Vec<(String, JournalEvent)> {
    events
        .into_iter()
        .map(|e| (encode_event(&e).0.to_string(), e))
        .collect()
}

// proves PGJ-18.1
#[tokio::test]
async fn fixed_command_set_gives_identical_results_on_postgres_and_memory() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let ledger = fresh_ledger();
    let (mem_j, mem_d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (pg_j, pg_d) = (
        PgJournalStore::new(pool.clone()),
        PgDigestStore::new(pool.clone()),
    );
    mem_j.create_ledger(&ledger).await.expect("memory ledger");
    pg_j.create_ledger(&ledger).await.expect("pg ledger");

    let mem = script(&mem_j, &mem_d, &ledger).await;
    let pg = script(&pg_j, &pg_d, &ledger).await;
    assert_eq!(mem.len(), pg.len());
    for (i, (m, p)) in mem.iter().zip(&pg).enumerate() {
        assert_eq!(m, p, "step {i} differs between memory and Postgres");
    }
    assert!(
        mem.iter().any(|s| s.contains("Ok(BlockHeight(")) && mem.iter().any(|s| s.contains("Err(")),
        "the script must contain both accepted and refused steps"
    );
    assert!(
        mem.windows(2)
            .any(|w| w[0] == "Err(DigestExists)" && w[1] == "Err(Journal(VersionConflict))"),
        "a covered digest and a stale block are refused the same way on both"
    );

    let (mem_tip, pg_tip) = (mem_j.load_tip(&ledger).await, pg_j.load_tip(&ledger).await);
    assert_eq!(mem_tip, pg_tip, "load_tip differs");
    assert!(
        matches!(mem_tip, Ok(ref t) if t.next_height() >= 2),
        "unexpected tip: {mem_tip:?}"
    );

    let stored = pg_events(&pool, &ledger).await;
    let (digest_events, journal_events): (Vec<_>, Vec<_>) =
        stored.into_iter().partition(|(k, _)| k == "DigestCreated");
    assert_eq!(
        journal_events,
        with_kinds(mem_j.events(&ledger)),
        "journal events differ"
    );
    assert_eq!(
        digest_events,
        with_kinds(mem_d.events()),
        "digest events differ"
    );
    assert!(!digest_events.is_empty());
}

// proves PGJ-18.1
#[tokio::test]
async fn unknown_ledger_errors_match() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let ledger = fresh_ledger();
    let mem = MemoryJournalStore::default();
    let pg = PgJournalStore::new(pool);
    let (m, p) = (mem.load_tip(&ledger).await, pg.load_tip(&ledger).await);
    assert_eq!(m, p);
    assert_eq!(p, Err(AppError::UnknownLedger));
    assert_eq!(
        mem.revisions(&ledger, 0..1).await,
        pg.revisions(&ledger, 0..1).await
    );
}
