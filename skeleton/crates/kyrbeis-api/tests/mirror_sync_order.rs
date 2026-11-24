//! Pins the exact publish calls of one mirror sync pass: order, entries
//! already mirrored (also listed twice), pending anchors and an anchor of
//! another ledger.
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_api::backend::{Backend, LedgerReads, LedgerWrites};
use kyrbeis_api::loops::mirror_sync::sync;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use serde_json::json;
use std::sync::Mutex;

/// Returns fixed entries and records every publish.
struct Recording {
    entries: Vec<MirrorEntry>,
    published: Mutex<Vec<MirrorEntry>>,
}

impl Mirror for Recording {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        self.published.lock().unwrap().push(entry.clone());
        Ok(())
    }
    async fn entries(&self, _ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        Ok(self.entries.clone())
    }
}

async fn put_and_digest(b: &dyn Backend, l: &LedgerId, n: u32) -> DigestId {
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": uuid::Uuid::new_v4().to_string(), "op": "put",
         "data": {"n": n}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(l, req).await.expect("commit");
    b.issue_digest(l).await.expect("digest")
}

async fn anchor(w: &MemoryWiring, owner: &LedgerId, id: &DigestId, proof: Option<u8>) {
    let state = match proof {
        Some(tag) => AnchorState::Confirmed {
            bitcoin_height: 1,
            bitcoin_block_hash: [9u8; 32],
            proof_bytes: vec![tag],
        },
        None => AnchorState::Pending {
            receipts: Vec::new(),
        },
    };
    let a = Anchor {
        digest_id: id.clone(),
        ledger: owner.clone(),
        root: [0u8; 32],
        state,
        version: 0,
        attempts: 0,
        requested_at: 0,
        submitted_at: None,
        last_error: None,
    };
    w.anchors.save(&a, None).await.expect("anchor");
}

#[tokio::test]
async fn sync_publishes_the_pinned_calls_in_digest_order() {
    let w = MemoryWiring::new();
    let l = w.create_ledger("books".into()).await.expect("ledger");
    w.create_table(&l, "invoices".into()).await.expect("table");
    let other = w.create_ledger("other".into()).await.expect("ledger");
    let mut ids = Vec::new();
    for n in 0..5 {
        ids.push(put_and_digest(&w, &l, n).await);
    }
    let list = w.list_digests(&l).await.expect("list");
    let base = |i: usize, ots: Option<Vec<u8>>| {
        let (id, d) = list.iter().find(|(id, _)| *id == ids[i]).expect("digest");
        MirrorEntry {
            ledger: l.clone(),
            digest_id: id.clone(),
            tree_size: d.tree_size,
            root: d.root,
            issued_at: d.issued_at.clone(),
            ots,
        }
    };
    // 0: new, confirmed. 1: listed twice, first without proof, confirmed.
    // 2: listed twice, first with proof. 3: new, pending. 4: new, anchor of another ledger.
    anchor(&w, &l, &ids[0], Some(10)).await;
    anchor(&w, &l, &ids[1], Some(11)).await;
    anchor(&w, &l, &ids[2], Some(12)).await;
    anchor(&w, &l, &ids[3], None).await;
    anchor(&w, &other, &ids[4], Some(14)).await;
    let mirror = Recording {
        entries: vec![
            base(1, None),
            base(2, Some(vec![2])),
            base(1, Some(vec![1])),
            base(2, None),
        ],
        published: Mutex::new(Vec::new()),
    };

    let count = sync(&w.digests, &w.anchors, &mirror, &w.catalog)
        .await
        .expect("sync");

    let want = vec![
        base(0, None),
        base(0, Some(vec![10])),
        base(1, Some(vec![11])),
        base(3, None),
        base(4, None),
    ];
    assert_eq!(*mirror.published.lock().unwrap(), want);
    assert_eq!(count, want.len());
}
