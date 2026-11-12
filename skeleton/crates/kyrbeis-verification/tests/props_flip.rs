//! Property 2: flipping any one byte of a stored revision is found.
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
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, collect_inputs,
};
use kyrbeis_verification::domain::{TamperFinding, VerificationInputs, VerifyConfig, verify};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

async fn build(steps: Vec<Step>) -> VerificationInputs {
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
        let block = CommitBlock {
            ledger: ledger.clone(),
            writes: step.writes,
        };
        let _ = commit_block(&journal, block).await;
        for _ in 0..step.digests_after {
            let command = IssueDigest {
                ledger: ledger.clone(),
            };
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
    collect_inputs(
        &ReadJournal(&journal),
        &ReadDigests(&digests),
        &ReadAnchors(&anchors),
        &ReadMirror(&mirror),
        &ReadHeaders(&headers),
        &now,
        &ledger,
    )
    .await
    .expect("collect")
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_flip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves V2
    #[test]
    fn any_single_byte_flip_is_found(
        steps in arb_steps(),
        pick in any::<prop::sample::Index>(),
        in_leaf in any::<bool>(),
        byte in any::<prop::sample::Index>(),
        mask in 1u8..=255,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let mut inputs = rt.block_on(build(steps));
        prop_assume!(!inputs.revisions.is_empty());
        let i = pick.index(inputs.revisions.len());
        let rev = &mut inputs.revisions[i];
        let seq = rev.seq;
        if in_leaf {
            let b = byte.index(rev.leaf_hash.len());
            rev.leaf_hash[b] ^= mask;
        } else {
            prop_assume!(!rev.canonical_bytes.is_empty());
            let b = byte.index(rev.canonical_bytes.len());
            rev.canonical_bytes[b] ^= mask;
        }
        let report = verify(&inputs, &VerifyConfig::default()).expect("verify");
        prop_assert!(!report.clean(), "no findings after flip at seq {:?}", seq);
        let found = report.findings.iter().any(
            |f| matches!(f, TamperFinding::RevisionAltered { seq: s, .. } if *s == seq),
        );
        prop_assert!(found, "no RevisionAltered for {:?}: {:?}", seq, report);
    }
}
