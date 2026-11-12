//! Property 1: a ledger built through the real handlers is clean.
use crate::support::headers::{FixedClock, ScriptedHeaders};
use crate::support::strategies::{Step, TABLES, arb_steps};
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::{
    CommitBlock, CreateLedger, CreateTable, DigestStore, IssueDigest, MemoryClock,
    MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table,
    issue_digest,
};
use kyrbeis_mirror::memory::MemoryMirror;
use kyrbeis_verification::app::{
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, verify_ledger,
};
use kyrbeis_verification::domain::VerifyConfig;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

async fn run(steps: Vec<Step>) -> (bool, bool, String) {
    let (journal, digests) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (clock, ids) = (MemoryClock::default(), MemoryIds::default());
    let (anchors, mirror) = (MemoryAnchorStore::new(), MemoryMirror::new());
    let ledger = create_ledger(&journal, &ids, CreateLedger { name: "l".into() })
        .await
        .expect("ledger");
    for t in TABLES {
        let table = CreateTable {
            ledger: ledger.clone(),
            name: t.into(),
        };
        create_table(&journal, table).await.expect("table");
    }
    for step in steps {
        // Rejected blocks (wrong expected version) leave no trace; ignore them.
        let block = CommitBlock {
            ledger: ledger.clone(),
            writes: step.writes,
        };
        let _ = commit_block(&journal, block).await;
        for _ in 0..step.digests_after {
            let command = IssueDigest {
                ledger: ledger.clone(),
            };
            // An empty journal cannot be digested; ignore that error.
            let Ok(id) = issue_digest(&journal, &digests, &clock, &ids, command).await else {
                continue;
            };
            let d = digests.get(&ledger, &id).await.expect("get").expect("some");
            let entry = MirrorEntry {
                ledger: ledger.clone(),
                digest_id: id,
                tree_size: d.tree_size,
                root: d.root,
                issued_at: d.issued_at,
                ots: None,
            };
            let _ = mirror.publish(&entry).await; // same-tip duplicate conflicts; keep first
        }
    }
    let headers = ScriptedHeaders::new();
    let now = FixedClock("2026-01-01T00:00:00Z".to_string());
    let report = verify_ledger(
        &ReadJournal(&journal),
        &ReadDigests(&digests),
        &ReadAnchors(&anchors),
        &ReadMirror(&mirror),
        &ReadHeaders(&headers),
        &now,
        &ledger,
        &VerifyConfig::default(),
    )
    .await
    .expect("verify");
    (report.clean(), report.complete(), format!("{report:?}"))
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_clean.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves V-REP
    #[test]
    fn real_handlers_build_a_clean_ledger(steps in arb_steps()) {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let (clean, complete, text) = rt.block_on(run(steps));
        prop_assert!(clean, "findings: {}", text);
        prop_assert!(complete, "incomplete: {}", text);
    }
}
