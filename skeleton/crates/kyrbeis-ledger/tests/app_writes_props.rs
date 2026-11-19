//! Property 11: writes are counted exactly (JRN-14.5, JRN-17.1, JRN-17.2).

use crate::app_writes_support::*;

/// Runs every step, checking the counter total after each one.
async fn run(steps: Vec<Step>) -> Result<(), TestCaseError> {
    let w = World {
        store: MemoryJournalStore::default(),
        digests: MemoryDigestStore::default(),
        clock: MemoryClock::default(),
        ids: MemoryIds::default(),
    };
    let ledger = create_ledger(
        &w.store,
        &w.ids,
        CreateLedger {
            name: "books".into(),
        },
    )
    .await
    .expect("ledger");
    let ghost = LedgerId::new("ghost".into());
    let mut model = Model::default();
    let mut issued: Vec<DigestId> = Vec::new();
    // Tree size of the newest digest; a second digest at the same size is DigestExists.
    let mut digested_at = 0u64;
    let mut total = w.total();
    for step in steps {
        // `Some(true)` means the step is a command that must succeed, `Some(false)`
        // a command that must fail, `None` a query.
        let command: Option<bool> = match step {
            Step::CreateTable(i) => {
                let name = TABLES[i];
                let res = create_table(
                    &w.store,
                    CreateTable {
                        ledger: ledger.clone(),
                        name: name.into(),
                    },
                )
                .await;
                let fresh = !model.tables.iter().any(|t| t == name);
                prop_assert_eq!(res.is_ok(), fresh);
                if fresh {
                    model.tables.push(name.to_string());
                }
                Some(res.is_ok())
            }
            Step::Commit(seed) => {
                let block = draw_block(&model, seed);
                let expected = model.expected_error(&block);
                let res = commit_block(
                    &w.store,
                    CommitBlock {
                        ledger: ledger.clone(),
                        writes: to_reals(&block),
                    },
                )
                .await;
                prop_assert_eq!(res.is_ok(), expected.is_none());
                model.apply(&block);
                Some(res.is_ok())
            }
            Step::CommitEmpty => {
                let res = commit_block(
                    &w.store,
                    CommitBlock {
                        ledger: ledger.clone(),
                        writes: vec![],
                    },
                )
                .await;
                prop_assert!(res.is_err());
                Some(false)
            }
            Step::CommitUnknownLedger(seed) => {
                let writes = to_reals(&draw_block(&model, seed));
                let res = commit_block(
                    &w.store,
                    CommitBlock {
                        ledger: ghost.clone(),
                        writes,
                    },
                )
                .await;
                prop_assert!(res.is_err());
                Some(false)
            }
            Step::CreateTableUnknownLedger => {
                let res = create_table(
                    &w.store,
                    CreateTable {
                        ledger: ghost.clone(),
                        name: "invoices".into(),
                    },
                )
                .await;
                prop_assert!(res.is_err());
                Some(false)
            }
            Step::IssueDigest => {
                let res = issue_digest(
                    &w.store,
                    &w.digests,
                    &w.clock,
                    &w.ids,
                    IssueDigest {
                        ledger: ledger.clone(),
                    },
                )
                .await;
                prop_assert_eq!(res.is_ok(), model.next_seq > digested_at);
                if res.is_ok() {
                    digested_at = model.next_seq;
                }
                if let Ok(id) = &res {
                    issued.push(id.clone());
                }
                Some(res.is_ok())
            }
            Step::IssueDigestUnknownLedger => {
                let res = issue_digest(
                    &w.store,
                    &w.digests,
                    &w.clock,
                    &w.ids,
                    IssueDigest {
                        ledger: ghost.clone(),
                    },
                )
                .await;
                prop_assert!(res.is_err());
                Some(false)
            }
            Step::GetDocument(seed) => {
                let (t, d) = pick_doc(&model, seed);
                let _ = get_document(&w.store, &ledger, &t, &d).await;
                None
            }
            Step::GetHistory(seed) => {
                let (t, d) = pick_doc(&model, seed);
                let _ = get_history(&w.store, &ledger, &t, &d).await;
                None
            }
            Step::GetDigest(i) => {
                let _ = get_digest(&w.digests, &ledger, &pick(&issued, i)).await;
                None
            }
            Step::ProveInclusion(seq, i) => {
                let _ =
                    prove_inclusion(&w.store, &w.digests, &ledger, seq, &pick(&issued, i)).await;
                None
            }
            Step::ProveConsistency(a, b) => {
                let _ = prove_consistency(
                    &w.store,
                    &w.digests,
                    &ledger,
                    &pick(&issued, a),
                    &pick(&issued, b),
                )
                .await;
                None
            }
        };
        let now = w.total();
        match command {
            // proves JRN-17.1: a successful command adds exactly one write
            Some(true) => prop_assert_eq!(now, total + 1),
            // proves JRN-14.5: a failing command writes nothing
            Some(false) => prop_assert_eq!(now, total),
            // proves JRN-17.2: a query never writes
            None => prop_assert_eq!(now, total),
        }
        total = now;
    }
    Ok(())
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 11: Writes are counted exactly
    // proves JRN-14.5, JRN-17.1, JRN-17.2
    #[test]
    fn writes_are_counted_exactly(steps in prop::collection::vec(arb_step(), 1..30)) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(run(steps))?;
    }
}
