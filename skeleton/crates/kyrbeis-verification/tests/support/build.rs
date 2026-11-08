//! Builds a small ledger through the real handlers over the memory stores.
use super::counting::Counting;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, WriteOp,
};
use kyrbeis_ledger::{
    CommitBlock, CreateLedger, CreateTable, DigestStore, IssueDigest, MemoryClock,
    MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table,
    issue_digest,
};
use kyrbeis_mirror::memory::MemoryMirror;

pub struct Built {
    pub ledger: LedgerId,
    pub digest_id: DigestId,
    pub journal: Counting<MemoryJournalStore>,
    pub digests: Counting<MemoryDigestStore>,
    pub anchors: Counting<MemoryAnchorStore>,
    pub mirror: Counting<MemoryMirror>,
}

fn write(doc: &str, n: u64) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new("t").expect("table"),
        document_id: DocumentId::new(doc).expect("doc"),
        expected_version: None,
        op: WriteOp::Put {
            data: serde_json::json!({ "n": n }),
        },
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    }
}

/// Two blocks, one digest, one mirror entry and one anchor, then counters are attached.
pub async fn build() -> Built {
    let (journal, digests) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (clock, ids) = (MemoryClock::default(), MemoryIds::default());
    let (anchors, mirror) = (MemoryAnchorStore::new(), MemoryMirror::new());
    let ledger = create_ledger(&journal, &ids, CreateLedger { name: "l".into() })
        .await
        .expect("ledger");
    let table = CreateTable {
        ledger: ledger.clone(),
        name: "t".into(),
    };
    create_table(&journal, table).await.expect("table");
    for (doc, n) in [
        ("00000000-0000-4000-8000-000000000001", 1),
        ("00000000-0000-4000-8000-000000000002", 2),
    ] {
        let block = CommitBlock {
            ledger: ledger.clone(),
            writes: vec![write(doc, n)],
        };
        commit_block(&journal, block).await.expect("block");
    }
    let command = IssueDigest {
        ledger: ledger.clone(),
    };
    let digest_id = issue_digest(&journal, &digests, &clock, &ids, command)
        .await
        .expect("digest");
    let digest = digests
        .get(&ledger, &digest_id)
        .await
        .expect("get")
        .expect("some");
    let entry = MirrorEntry {
        ledger: ledger.clone(),
        digest_id: digest_id.clone(),
        tree_size: digest.tree_size,
        root: digest.root,
        issued_at: digest.issued_at.clone(),
        ots: None,
    };
    mirror.publish(&entry).await.expect("publish");
    let anchor = Anchor {
        digest_id: digest_id.clone(),
        ledger: ledger.clone(),
        root: digest.root,
        state: AnchorState::Requested,
        version: 0,
        attempts: 0,
        requested_at: 0,
        submitted_at: None,
        last_error: None,
    };
    anchors.save(&anchor, None).await.expect("anchor");
    Built {
        ledger,
        digest_id,
        journal: Counting::new(journal),
        digests: Counting::new(digests),
        anchors: Counting::new(anchors),
        mirror: Counting::new(mirror),
    }
}
