//! A ledger built through the real handlers on Postgres verifies clean.
//! proves V-TST.4, V-TST.5, V-TST.6, V-THR.1, V-THR.2
use crate::support::headers::FixedClock;
use crate::support::pg::{PgIds, test_pool};
use crate::support::pg_fixtures::{confirmed_anchor, headers_with};
use crate::support::tamper::purge;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, WriteOp,
};
use kyrbeis_ledger::{
    CommitBlock, CreateLedger, CreateTable, DigestStore, IssueDigest, commit_block, create_ledger,
    create_table, issue_digest,
};
use kyrbeis_mirror::memory::MemoryMirror;
use kyrbeis_pg::{PgAnchorStore, PgDigestStore, PgJournalStore};
use kyrbeis_verification::app::{
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, verify_ledger,
};
use kyrbeis_verification::domain::VerifyConfig;

fn write(n: u64) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new("t").expect("table"),
        document_id: DocumentId::new(&format!("00000000-0000-4000-8000-{n:012}")).expect("doc"),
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

#[tokio::test]
async fn no_tampering() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (journal, digests) = (
        PgJournalStore::new(pool.clone()),
        PgDigestStore::new(pool.clone()),
    );
    let anchors = PgAnchorStore::new(pool.clone());
    let (mirror, ids) = (MemoryMirror::new(), PgIds);
    let clock = kyrbeis_ledger::MemoryClock::default();
    let ledger = create_ledger(&journal, &ids, CreateLedger { name: "l".into() })
        .await
        .expect("ledger");
    let table = CreateTable {
        ledger: ledger.clone(),
        name: "t".into(),
    };
    create_table(&journal, table).await.expect("table");
    let mut message = [0u8; 32];
    for n in 1..=3u64 {
        let block = CommitBlock {
            ledger: ledger.clone(),
            writes: vec![write(n)],
        };
        commit_block(&journal, block).await.expect("block");
        // One digest only: the real header at the fixture height holds one message.
        if n < 3 {
            continue;
        }
        let command = IssueDigest {
            ledger: ledger.clone(),
        };
        let id = issue_digest(&journal, &digests, &clock, &ids, command)
            .await
            .expect("digest");
        let digest = digests.get(&ledger, &id).await.expect("get").expect("some");
        let entry = MirrorEntry {
            ledger: ledger.clone(),
            digest_id: id.clone(),
            tree_size: digest.tree_size,
            root: digest.root,
            issued_at: digest.issued_at.clone(),
            ots: None,
        };
        mirror.publish(&entry).await.expect("publish");
        let (anchor, m) = confirmed_anchor(&ledger, &id, digest.root);
        message = m;
        anchors.save(&anchor, None).await.expect("anchor");
    }
    let headers = headers_with(message);
    let report = verify_ledger(
        &ReadJournal(&journal),
        &ReadDigests(&digests),
        &ReadAnchors(&anchors),
        &ReadMirror(&mirror),
        &ReadHeaders(&headers),
        &FixedClock("2026-01-01T01:00:00Z".to_string()),
        &ledger,
        &VerifyConfig::default(),
    )
    .await
    .expect("verify");
    purge(&pool, &ledger).await;
    assert!(report.clean(), "{:?}", report.findings);
    assert!(report.complete(), "{:?}", report.incomplete);
}
