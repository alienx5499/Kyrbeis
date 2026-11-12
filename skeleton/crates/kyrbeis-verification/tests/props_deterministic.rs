//! Property 3: the Report is deterministic, sorted by the V-REP.2 key and free of duplicates.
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
use kyrbeis_verification::domain::report::sort_and_dedupe;
use kyrbeis_verification::domain::{VerificationInputs, VerifyConfig, verify};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::collections::BTreeMap;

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

/// One mutation: (kind, first pick, second pick, byte pick, mask).
type Mutation = (
    u8,
    prop::sample::Index,
    prop::sample::Index,
    prop::sample::Index,
    u8,
);

fn arb_mutations() -> impl Strategy<Value = Vec<Mutation>> {
    let one = (
        0u8..10,
        any::<prop::sample::Index>(),
        any::<prop::sample::Index>(),
        any::<prop::sample::Index>(),
        1u8..=255,
    );
    prop::collection::vec(one, 0..5)
}

fn mutate(inputs: &mut VerificationInputs, (kind, a, b, byte, mask): Mutation) {
    let (nr, nd, nm) = (
        inputs.revisions.len(),
        inputs.digests.len(),
        inputs.mirror.len(),
    );
    match kind {
        0 if nr > 0 => {
            let rev = &mut inputs.revisions[a.index(nr)];
            if rev.canonical_bytes.is_empty() {
                return;
            }
            let i = byte.index(rev.canonical_bytes.len());
            rev.canonical_bytes[i] ^= mask;
        }
        1 if nr > 0 => {
            let rev = &mut inputs.revisions[a.index(nr)];
            let i = byte.index(rev.leaf_hash.len());
            rev.leaf_hash[i] ^= mask;
        }
        2 if nr > 0 => {
            inputs.revisions.remove(a.index(nr));
        }
        3 if nr > 0 => {
            let copy = inputs.revisions[a.index(nr)].clone();
            inputs.revisions.insert(b.index(nr + 1), copy);
        }
        4 if nr > 1 => inputs.revisions.swap(a.index(nr), b.index(nr)),
        5 if nd > 0 => {
            inputs.digests.remove(a.index(nd));
        }
        6 if nd > 0 => {
            let root = &mut inputs.digests[a.index(nd)].1.root;
            let i = byte.index(root.len());
            root[i] ^= mask;
        }
        7 if nm > 0 => {
            inputs.mirror.remove(a.index(nm));
        }
        8 if nm > 0 => {
            let root = &mut inputs.mirror[a.index(nm)].root;
            let i = byte.index(root.len());
            root[i] ^= mask;
        }
        9 if nm > 0 => inputs.mirror[a.index(nm)].tree_size ^= u64::from(mask),
        _ => {}
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_deterministic.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves V-REP
    #[test]
    fn report_is_deterministic_sorted_and_unique(
        steps in arb_steps(),
        mutations in arb_mutations(),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        let mut inputs = rt.block_on(build(steps));
        for m in mutations {
            mutate(&mut inputs, m);
        }
        let cfg = VerifyConfig::default();
        let first = verify(&inputs, &cfg);
        let second = verify(&inputs, &cfg);
        prop_assert_eq!(&first, &second);
        if let Ok(report) = first {
            let sizes: BTreeMap<_, _> =
                inputs.digests.iter().map(|(id, d)| (id.clone(), d.tree_size)).collect();
            // Sorting and deduping an already ordered, unique list changes nothing.
            let again = sort_and_dedupe(report.findings.clone(), &sizes);
            prop_assert_eq!(&again, &report.findings);
        }
    }
}
