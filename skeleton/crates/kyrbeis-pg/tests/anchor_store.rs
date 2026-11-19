//! `PgAnchorStore` example tests (ANC-14.1 to ANC-14.4, ANC-16.5, ANC-16.7).
use crate::common::{seed_digest, test_pool};
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;
use kyrbeis_pg::PgAnchorStore;
use sqlx::PgPool;

fn anchor(ledger: &LedgerId, id: &DigestId, state: AnchorState) -> Anchor {
    Anchor {
        digest_id: id.clone(),
        ledger: ledger.clone(),
        root: [7u8; 32],
        state,
        version: 0,
        attempts: 0,
        requested_at: 1_700_000_000,
        submitted_at: None,
        last_error: None,
    }
}

fn receipts() -> Vec<Receipt> {
    vec![
        Receipt {
            calendar: "https://a.example".into(),
            bytes: vec![1, 2, 3],
        },
        Receipt {
            calendar: "https://b.example".into(),
            bytes: vec![],
        },
    ]
}

async fn setup() -> Option<(PgPool, PgAnchorStore, LedgerId, DigestId)> {
    let pool = test_pool().await?;
    let (ledger, id) = seed_digest(&pool).await;
    Some((pool.clone(), PgAnchorStore::new(pool), ledger, id))
}

fn is_conflict(e: &AnchoringError) -> bool {
    matches!(e, AnchoringError::StoreConflict)
}

// proves ANC-14.3: all four states round trip, stepping through versions.
#[tokio::test]
async fn all_four_states_round_trip() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    let mut a = anchor(&ledger, &id, AnchorState::Requested);
    store.save(&a, None).await.expect("insert");
    assert_eq!(store.get(&id).await.expect("get"), Some(a.clone()));

    a.version = 1;
    a.attempts = 1;
    a.submitted_at = Some(1_700_000_100);
    a.last_error = Some("slow".into());
    a.state = AnchorState::Pending {
        receipts: receipts(),
    };
    store.save(&a, Some(0)).await.expect("pending");
    assert_eq!(store.get(&id).await.expect("get"), Some(a.clone()));

    a.version = 2;
    a.state = AnchorState::Confirmed {
        bitcoin_height: 800_000,
        bitcoin_block_hash: [9u8; 32],
        proof_bytes: vec![5, 6, 7],
    };
    store.save(&a, Some(1)).await.expect("confirmed");
    assert_eq!(store.get(&id).await.expect("get"), Some(a));
}

// proves ANC-14.3: a failed anchor round trips.
#[tokio::test]
async fn failed_state_round_trips() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    let mut a = anchor(&ledger, &id, AnchorState::Requested);
    store.save(&a, None).await.expect("insert");
    a.version = 1;
    a.attempts = 5;
    a.state = AnchorState::Failed {
        reason: "calendar down".into(),
    };
    store.save(&a, Some(0)).await.expect("failed");
    assert_eq!(store.get(&id).await.expect("get"), Some(a));
}

#[tokio::test]
async fn get_of_unknown_id_is_none() {
    let Some((_pool, store, _ledger, _id)) = setup().await else {
        return;
    };
    let missing = DigestId::new("ffffffff-ffff-4fff-8fff-ffffffffffff".into());
    assert_eq!(store.get(&missing).await.expect("get"), None);
}

// proves ANC-14.2: a stale expected version conflicts and stores nothing.
#[tokio::test]
async fn stale_version_conflicts() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    let mut a = anchor(&ledger, &id, AnchorState::Requested);
    store.save(&a, None).await.expect("insert");
    let before = a.clone();
    a.version = 4;
    a.attempts = 3;
    let err = store.save(&a, Some(3)).await.expect_err("stale");
    assert!(is_conflict(&err), "{err:?}");
    assert_eq!(store.get(&id).await.expect("get"), Some(before));
}

// proves ANC-14.2: inserting twice conflicts; a nonzero version cannot insert.
#[tokio::test]
async fn second_insert_conflicts() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    let a = anchor(&ledger, &id, AnchorState::Requested);
    store.save(&a, None).await.expect("insert");
    let err = store.save(&a, None).await.expect_err("second insert");
    assert!(is_conflict(&err), "{err:?}");
    let mut b = a.clone();
    b.version = 1;
    let (_l, other) = seed_digest(&_pool).await;
    b.digest_id = other;
    assert!(is_conflict(
        &store.save(&b, None).await.expect_err("v1 insert")
    ));
}

// proves ANC-14.2: updating a missing row conflicts.
#[tokio::test]
async fn update_of_missing_row_conflicts() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    let mut a = anchor(&ledger, &id, AnchorState::Requested);
    a.version = 1;
    let err = store.save(&a, Some(0)).await.expect_err("missing");
    assert!(is_conflict(&err), "{err:?}");
}

// proves ANC-14.1: list_pending returns pending anchors only, within the limit.
#[tokio::test]
async fn list_pending_returns_pending_only() {
    let Some((pool, store, ledger, id)) = setup().await else {
        return;
    };
    let mut a = anchor(
        &ledger,
        &id,
        AnchorState::Pending {
            receipts: receipts(),
        },
    );
    store.save(&a, None).await.expect("pending");
    let (l2, id2) = seed_digest(&pool).await;
    store
        .save(&anchor(&l2, &id2, AnchorState::Requested), None)
        .await
        .expect("requested");
    let pending = store.list_pending(1_000_000).await.expect("list");
    assert!(
        pending
            .iter()
            .all(|p| matches!(p.state, AnchorState::Pending { .. }))
    );
    assert!(pending.contains(&a));
    assert!(!pending.iter().any(|p| p.digest_id == id2));
    assert!(store.list_pending(0).await.expect("zero").is_empty());
    a.attempts = 0;
}

// proves ANC-14.1: last_submitted_at is the ledger's latest submission.
#[tokio::test]
async fn last_submitted_at_is_per_ledger_maximum() {
    let Some((_pool, store, ledger, id)) = setup().await else {
        return;
    };
    assert_eq!(store.last_submitted_at(&ledger).await.expect("none"), None);
    let mut a = anchor(
        &ledger,
        &id,
        AnchorState::Pending {
            receipts: receipts(),
        },
    );
    a.submitted_at = Some(1_700_000_500);
    store.save(&a, None).await.expect("insert");
    assert_eq!(
        store.last_submitted_at(&ledger).await.expect("some"),
        Some(1_700_000_500)
    );
}

// proves ANC-14.4: a database failure gives a short fixed message.
#[tokio::test]
async fn database_failure_message_is_fixed() {
    let Some((pool, store, ledger, _id)) = setup().await else {
        return;
    };
    // The digest row does not exist, so the foreign key fails.
    let ghost = DigestId::new("eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee".into());
    let err = store
        .save(&anchor(&ledger, &ghost, AnchorState::Requested), None)
        .await
        .expect_err("foreign key");
    assert_eq!(err, AnchoringError::Port("database error".into()));
    pool.close().await;
    let err = store.get(&ghost).await.expect_err("closed pool");
    let text = format!("{err:?}");
    assert!(
        text.len() < 60 && !text.contains("SELECT") && !text.contains("postgres"),
        "{text}"
    );
}

// proves ANC-14.4: a row that does not fit its state is a bad stored row.
#[tokio::test]
async fn row_not_fitting_state_is_bad_stored_row() {
    let Some((pool, store, ledger, id)) = setup().await else {
        return;
    };
    store
        .save(&anchor(&ledger, &id, AnchorState::Requested), None)
        .await
        .expect("insert");
    // `failed` without a reason does not fit its state either. Not `pending`:
    // list_pending in other tests reads every pending row in this shared database.
    sqlx::query("UPDATE anchors SET state = 'failed' WHERE digest_id = $1")
        .bind(id.as_str())
        .execute(&pool)
        .await
        .expect("corrupt");
    let err = store.get(&id).await.expect_err("bad row");
    assert_eq!(err, AnchoringError::Port("bad stored row".into()));
}

// One query loads the anchors of several digests; unknown ids are skipped.
#[tokio::test]
async fn get_many_loads_matching_anchors_in_one_query() {
    let Some((pool, store, ledger, id)) = setup().await else {
        return;
    };
    let (ledger2, id2) = seed_digest(&pool).await;
    let a = anchor(&ledger, &id, AnchorState::Requested);
    let b = anchor(&ledger2, &id2, AnchorState::Failed { reason: "x".into() });
    store.save(&a, None).await.expect("a");
    store.save(&b, None).await.expect("b");
    let unknown = DigestId::new("00000000-0000-4000-8000-ffffffffffff".to_string());
    let mut got = store
        .get_many(&[id2.clone(), unknown, id.clone()])
        .await
        .expect("many");
    got.sort_by(|x, y| x.digest_id.cmp(&y.digest_id));
    let mut want = vec![a, b];
    want.sort_by(|x, y| x.digest_id.cmp(&y.digest_id));
    assert_eq!(got, want);
    assert!(store.get_many(&[]).await.expect("empty").is_empty());
}
