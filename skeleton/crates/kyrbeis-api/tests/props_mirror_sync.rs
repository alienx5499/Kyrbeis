// Property 8: mirror sync is idempotent and monotonic.
// proves LOOP-2.2, LOOP-2.3, LOOP-2.4
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_api::backend::{Backend, LedgerReads};
use kyrbeis_api::loops::mirror_sync::sync;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::json;
use std::collections::BTreeMap;

async fn new_ledger(b: &dyn Backend) -> LedgerId {
    let l = b.create_ledger("books".into()).await.expect("ledger");
    b.create_table(&l, "invoices".into()).await.expect("table");
    l
}

async fn put_and_digest(b: &dyn Backend, l: &LedgerId, n: u32) -> DigestId {
    let id = uuid::Uuid::new_v4().to_string();
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": id, "op": "put", "data": {"n": n}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(l, req).await.expect("commit");
    b.issue_digest(l).await.expect("digest")
}

/// 0 = no anchor, 1 = pending, 2 = confirmed.
async fn set_anchor(w: &MemoryWiring, l: &LedgerId, id: &DigestId, kind: u8, tag: u8) {
    let digest = w
        .list_digests(l)
        .await
        .expect("list")
        .into_iter()
        .find(|(d, _)| d == id)
        .expect("digest")
        .1;
    let proof = vec![tag, 7, 7];
    let existing = w.anchors.get(id).await.expect("get");
    let state = match kind {
        0 => return,
        1 => AnchorState::Pending {
            receipts: Vec::new(),
        },
        _ => AnchorState::Confirmed {
            bitcoin_height: 1,
            bitcoin_block_hash: [9u8; 32],
            proof_bytes: proof,
        },
    };
    let mut a = Anchor {
        digest_id: id.clone(),
        ledger: l.clone(),
        root: digest.root,
        state,
        version: 0,
        attempts: 0,
        requested_at: 0,
        submitted_at: None,
        last_error: None,
    };
    match existing {
        Some(prev) if matches!(prev.state, AnchorState::Confirmed { .. }) => {}
        Some(prev) => {
            a.version = prev.version + 1;
            w.anchors
                .save(&a, Some(prev.version))
                .await
                .expect("update");
        }
        None => w.anchors.save(&a, None).await.expect("insert"),
    }
}

async fn snapshot(w: &MemoryWiring, ledgers: &[LedgerId]) -> BTreeMap<String, MirrorEntry> {
    let mut out = BTreeMap::new();
    for l in ledgers {
        for e in w.mirror.entries(l).await.expect("entries") {
            out.insert(format!("{:?}", e.digest_id), e);
        }
    }
    out
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_mirror_sync.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // Stage one anchors some digests; stage two advances anchors; each stage is synced
    // several times. Repeats change nothing and no entry ever loses its `.ots` bytes.
    #[test]
    fn mirror_sync_is_idempotent_and_monotonic(
        specs in proptest::collection::vec((0usize..3, 0u8..3, 0u8..3), 1..8),
        repeats in 1usize..4,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let w = MemoryWiring::new();
            let mut ledgers = Vec::new();
            for _ in 0..3 {
                ledgers.push(new_ledger(&w).await);
            }
            let mut digests = Vec::new();
            for (n, (which, _, _)) in specs.iter().enumerate() {
                let l = &ledgers[*which];
                digests.push((l.clone(), put_and_digest(&w, l, n as u32).await));
            }
            let mut prev = snapshot(&w, &ledgers).await;
            prop_assert!(prev.is_empty());
            for stage in 0..2u8 {
                for (i, (l, id)) in digests.iter().enumerate() {
                    let kind = if stage == 0 { specs[i].1 } else { specs[i].2.max(specs[i].1) };
                    set_anchor(&w, l, id, kind, i as u8).await;
                }
                let mut settled: Option<BTreeMap<String, MirrorEntry>> = None;
                for _ in 0..repeats {
                    sync(&w.digests, &w.anchors, &w.mirror, &w.catalog).await.expect("sync");
                    let now = snapshot(&w, &ledgers).await;
                    for (k, old) in &prev {
                        let new = now.get(k).expect("entry kept");
                        prop_assert!(old.ots.is_none() || new.ots == old.ots, "ots lost or changed");
                    }
                    if let Some(s) = &settled {
                        prop_assert_eq!(s, &now);
                    }
                    settled = Some(now.clone());
                    prev = now;
                }
                prop_assert_eq!(prev.len(), digests.len(), "every digest published");
                let again = sync(&w.digests, &w.anchors, &w.mirror, &w.catalog).await.expect("sync");
                prop_assert_eq!(again, 0, "a settled sync publishes nothing");
            }
            for (i, (_, id)) in digests.iter().enumerate() {
                let e = prev.get(&format!("{:?}", id)).expect("entry");
                prop_assert_eq!(e.ots.is_some(), specs[i].1.max(specs[i].2) == 2 || specs[i].1 == 2);
            }
            Ok(())
        })?;
    }
}
