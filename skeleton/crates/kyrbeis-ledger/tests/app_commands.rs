// Examples for the journal command handlers over the memory adapters (task 5.1).

use crate::app_commands_support::*;

// proves JRN-14.1, JRN-14.2, JRN-14.3, JRN-14.4: each command returns only an id or ().
#[tokio::test]
async fn commands_return_only_ids() {
    let w = world();
    let ledger: LedgerId = create_ledger(&w.store, &w.ids, CreateLedger { name: "x".into() })
        .await
        .expect("ledger");
    let unit: () = create_table(
        &w.store,
        CreateTable {
            ledger: ledger.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("table");
    assert_eq!(unit, ());
    let height: BlockHeight = commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    assert_eq!(height, BlockHeight(0));
    let digest_id: DigestId = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest");
    assert!(!digest_id.as_str().is_empty());
    assert_eq!(
        commit(&w, &ledger, vec![]).await,
        Err(AppError::Journal(JournalError::EmptyBlock))
    );
    let h2 = commit(&w, &ledger, vec![put("invoices")]).await;
    assert_eq!(h2, Err(AppError::Journal(JournalError::VersionConflict)));
}

// proves JRN-11.3, JRN-14.4: one DigestCreated, carrying the stored Digest.
#[tokio::test]
async fn digest_created_saved_exactly_once() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    let id = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest");
    let stored = kyrbeis_ledger::app::DigestStore::get(&w.digests, &ledger, &id)
        .await
        .expect("get")
        .expect("present");
    assert_eq!(
        w.digests.events(),
        vec![JournalEvent::DigestCreated {
            digest: stored.clone()
        }]
    );
    assert_eq!(w.digests.writes(), 1);
    assert_eq!(stored.tree_size, 1);
}

// proves JRN-17.1: create_ledger, create_table, append_block each add one write.
#[tokio::test]
async fn each_successful_command_adds_one_write() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    assert_eq!(w.store.writes(), 2);
    commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    assert_eq!(w.store.writes(), 3);
    let events = w.store.events(&ledger);
    assert!(matches!(
        events.first(),
        Some(JournalEvent::TableCreated { .. })
    ));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, JournalEvent::BlockCommitted { .. }))
    );
}

// proves JRN-13.2, T6.1: a stale first_seq is a version conflict and nothing is stored.
#[tokio::test]
async fn stale_first_seq_is_rejected_and_writes_unchanged() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    let mut tip = LedgerTip::restore(ledger.clone(), Default::default(), [], [], 0);
    let _ = tip.create_table(TableName::new("invoices").expect("t"));
    let block = tip.commit_block(&[put("invoices")]).expect("block");
    w.store
        .append_block(&ledger, &block, &block.events)
        .await
        .expect("first");
    let writes = w.store.writes();
    let events = w.store.events(&ledger).len();
    let again = w.store.append_block(&ledger, &block, &block.events).await;
    assert_eq!(again, Err(AppError::Journal(JournalError::VersionConflict)));
    assert_eq!(w.store.writes(), writes);
    assert_eq!(w.store.events(&ledger).len(), events);
    let tip = w.store.load_tip(&ledger).await.expect("tip");
    assert_eq!(tip.next_seq(), 1);
}

// A second digest at a tree size already covered is `DigestExists`, as in Postgres.
#[tokio::test]
async fn digest_at_covered_tree_size_is_digest_exists() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    let issue = || {
        issue_digest(
            &w.store,
            &w.digests,
            &w.clock,
            &w.ids,
            IssueDigest {
                ledger: ledger.clone(),
            },
        )
    };
    issue().await.expect("first digest");
    assert_eq!(issue().await, Err(AppError::DigestExists));
    assert_eq!(w.digests.writes(), 1);
    assert_eq!(w.digests.events().len(), 1);
}

// proves JRN-14.5: failing commands write to no port.
#[tokio::test]
async fn failing_commands_write_nothing() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    let (s, d) = (w.store.writes(), w.digests.writes());
    assert_eq!(
        commit(&w, &ledger, vec![put("nope")]).await,
        Err(AppError::Journal(JournalError::UnknownTable))
    );
    assert_eq!(
        create_table(
            &w.store,
            CreateTable {
                ledger: ledger.clone(),
                name: "invoices".into()
            }
        )
        .await,
        Err(AppError::Journal(JournalError::TableExists))
    );
    assert_eq!(
        create_table(
            &w.store,
            CreateTable {
                ledger: ledger.clone(),
                name: "Bad Name".into()
            }
        )
        .await,
        Err(AppError::Journal(JournalError::InvalidTableName))
    );
    let empty = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await;
    assert_eq!(empty, Err(AppError::Journal(JournalError::EmptyLedger)));
    assert_eq!((w.store.writes(), w.digests.writes()), (s, d));
}

// proves JRN-14.5: an unknown ledger gives UnknownLedger and writes nothing.
#[tokio::test]
async fn unknown_ledger_gives_unknown_ledger() {
    let w = world();
    let ghost = LedgerId::new("ghost".into());
    assert_eq!(
        commit(&w, &ghost, vec![put("invoices")]).await,
        Err(AppError::UnknownLedger)
    );
    assert_eq!(
        create_table(
            &w.store,
            CreateTable {
                ledger: ghost.clone(),
                name: "invoices".into()
            }
        )
        .await,
        Err(AppError::UnknownLedger)
    );
    let r = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest { ledger: ghost },
    )
    .await;
    assert_eq!(r, Err(AppError::UnknownLedger));
    assert_eq!((w.store.writes(), w.digests.writes()), (0, 0));
}

// proves JRN-13.1: load_tip rebuilds the tip from stored tables, revisions and height.
#[tokio::test]
async fn load_tip_restores_stored_state() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    let tip = w.store.load_tip(&ledger).await.expect("tip");
    assert_eq!((tip.next_seq(), tip.next_height()), (1, 1));
    assert_eq!(tip.tables().len(), 1);
    let before = w.store.writes();
    let _ = w.store.revisions(&ledger, 0..10).await.expect("revs");
    assert_eq!(w.store.writes(), before);
}
