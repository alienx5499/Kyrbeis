//! Property 5: outbox order and acknowledgement (PGJ-14.3, PGJ-15.1, PGJ-15.3,
//! PGJ-15.4). Needs `DATABASE_URL`, else skips.
//!
//! The outbox is shared by every test, so each case finds its own events by
//! ledger id and compares them with the batch it stored in one `save` call.
mod common;

use common::{doc_id, fresh_ledger, table, test_pool};
use kyrbeis_ledger::domain::journal::{
    BlockHeight, Digest, DigestId, JournalEvent, LedgerId, RevisionSeq, Version,
};
use kyrbeis_ledger::{DigestStore, JournalStore};
use kyrbeis_pg::__test_support::encode_event;
use kyrbeis_pg::{PgDigestStore, PgJournalStore, PgOutbox};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sqlx::PgPool;

const BIG: u32 = 1_000_000;
const KINDS: [&str; 4] = [
    "TableCreated",
    "BlockCommitted",
    "RevisionAppended",
    "DigestCreated",
];

fn event() -> impl Strategy<Value = JournalEvent> {
    prop_oneof![
        (0u64..4).prop_map(|n| JournalEvent::TableCreated {
            table: table(["invoices", "notes", "a_b", "t1"][n as usize]),
        }),
        (0u64..1000, 0u64..1000, 0u64..1000).prop_map(|(h, f, l)| JournalEvent::BlockCommitted {
            height: BlockHeight(h),
            first_seq: RevisionSeq(f),
            last_seq: RevisionSeq(l),
        }),
        (0u64..1000, 0u64..4, 0u64..50, any::<[u8; 32]>()).prop_map(|(seq, d, v, leaf_hash)| {
            JournalEvent::RevisionAppended {
                seq: RevisionSeq(seq),
                table: table("invoices"),
                document_id: doc_id(d),
                version: Version(v),
                leaf_hash,
            }
        }),
        (0u64..1000, 1u64..1000, any::<[u8; 32]>()).prop_map(|(tip, size, root)| {
            JournalEvent::DigestCreated {
                digest: Digest {
                    tip_seq: RevisionSeq(tip),
                    tree_size: size,
                    root,
                    issued_at: "2026-01-01T00:00:00Z".to_string(),
                },
            }
        }),
    ]
}

fn kind_of(e: &JournalEvent) -> String {
    encode_event(e).0.to_string()
}

/// Stores `events` in one call under a fresh ledger; returns the ledger.
async fn store_batch(pool: &PgPool, events: &[JournalEvent]) -> LedgerId {
    let ledger = fresh_ledger();
    PgJournalStore::new(pool.clone())
        .create_ledger(&ledger)
        .await
        .expect("create ledger");
    let digest = Digest {
        tip_seq: RevisionSeq(0),
        tree_size: 1,
        root: [1; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    };
    let id = DigestId::new(format!("{}-d1", ledger.as_str()));
    PgDigestStore::new(pool.clone())
        .save(&ledger, &id, &digest, events)
        .await
        .expect("save batch");
    ledger
}

/// Outbox ids and kinds of one ledger, ascending by id.
async fn own_rows(pool: &PgPool, ledger: &LedgerId) -> Vec<(i64, String)> {
    sqlx::query_as("SELECT id, kind FROM outbox WHERE ledger_id = $1 ORDER BY id")
        .bind(ledger.as_str())
        .fetch_all(pool)
        .await
        .expect("own outbox rows")
}

async fn acked_at(pool: &PgPool, id: i64) -> Option<String> {
    sqlx::query_scalar("SELECT acked_at::text FROM outbox WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("read acked_at")
}

async fn check(
    events: Vec<JournalEvent>,
    limit: u32,
    ack_pick: usize,
) -> Result<(), TestCaseError> {
    let Some(pool) = test_pool().await else {
        return Ok(());
    };
    let ledger = store_batch(&pool, &events).await;
    let rows = own_rows(&pool, &ledger).await;
    let own_ids: Vec<i64> = rows.iter().map(|(id, _)| *id).collect();
    let outbox = PgOutbox::new(pool.clone());

    // Stored in given order with ascending ids (PGJ-14.3).
    prop_assert_eq!(rows.len(), events.len());
    prop_assert!(own_ids.windows(2).all(|w| w[0] < w[1]));

    // Per kind: own polled events equal the stored ones, in order (PGJ-15.1).
    for kind in KINDS {
        let want: Vec<&JournalEvent> = events.iter().filter(|e| kind_of(e) == kind).collect();
        let all = outbox.poll(kind, BIG).await.expect("poll");
        let ids: Vec<i64> = all.iter().map(|e| e.id).collect();
        prop_assert!(ids.windows(2).all(|w| w[0] < w[1]));
        let own: Vec<_> = all.iter().filter(|e| own_ids.contains(&e.id)).collect();
        prop_assert_eq!(own.len(), want.len());
        for (got, want) in own.iter().zip(want) {
            prop_assert_eq!(&got.event, want);
        }

        // A limited poll is at most `limit` long and ascending. Other tests share
        // the outbox, so it is not compared with `all`.
        let limited = outbox.poll(kind, limit).await.expect("limited poll");
        prop_assert!(limited.len() <= limit as usize);
        prop_assert!(limited.windows(2).all(|w| w[0].id < w[1].id));
    }

    // Ack hides the event; a second ack changes nothing (PGJ-15.3, PGJ-15.4).
    let (target, kind) = rows[ack_pick % rows.len()].clone();
    prop_assert!(acked_at(&pool, target).await.is_none());
    outbox.ack(target).await.expect("ack");
    let first = acked_at(&pool, target).await;
    prop_assert!(first.is_some());
    let after = outbox.poll(&kind, BIG).await.expect("poll after ack");
    prop_assert!(after.iter().all(|e| e.id != target));
    outbox.ack(target).await.expect("second ack");
    prop_assert_eq!(acked_at(&pool, target).await, first);
    let again = outbox
        .poll(&kind, BIG)
        .await
        .expect("poll after second ack");
    prop_assert!(again.iter().all(|e| e.id != target));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_outbox.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-15
    #[test]
    fn outbox_keeps_order_and_acknowledgement(
        events in prop::collection::vec(event(), 1..=8),
        limit in 0u32..6,
        ack_pick in 0usize..8,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(check(events, limit, ack_pick))?;
    }
}
