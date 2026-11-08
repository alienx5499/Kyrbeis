//! A ledger built through the real handlers on Postgres, with mirrored digests,
//! and a verification run over it. Shared by the `pg_*` tamper tests.
use super::headers::FixedClock;
use super::pg::PgIds;
use super::pg_fixtures::confirmed_anchor;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, WriteOp,
};
use kyrbeis_ledger::{
    CommitBlock, CreateLedger, CreateTable, DigestStore, Hash, IssueDigest, MemoryClock,
    commit_block, create_ledger, create_table, issue_digest,
};
use kyrbeis_mirror::memory::MemoryMirror;
use kyrbeis_pg::{PgAnchorStore, PgDigestStore, PgJournalStore};
use kyrbeis_verification::app::{
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, verify_ledger,
};
use kyrbeis_verification::domain::{Report, VerifyConfig};
use sqlx::PgPool;

/// A digest taken during the build.
pub struct BuiltDigest {
    pub id: DigestId,
    pub tree_size: u64,
    pub root: Hash,
}

/// One revision row as stored before any tampering.
pub struct Row {
    pub seq: u64,
    pub document_id: String,
    pub version: u64,
    pub bytes: Vec<u8>,
    pub leaf: Hash,
}

pub struct PgBuilt {
    pub ledger: LedgerId,
    pub digests: Vec<BuiltDigest>,
    pub rows: Vec<Row>,
    pub mirror: MemoryMirror,
}

pub fn document_id(n: u64) -> String {
    format!("00000000-0000-4000-8000-{n:012}")
}

fn write(n: u64) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new("t").expect("table"),
        document_id: DocumentId::new(&document_id(n)).expect("doc"),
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

/// `blocks` blocks of one revision each; a digest, mirrored, after each block
/// number in `digest_after` (1-based). No anchors are saved.
pub async fn build_pg(pool: &PgPool, blocks: u64, digest_after: &[u64]) -> PgBuilt {
    build_pg_with(pool, blocks, digest_after, &[]).await
}

/// As `build_pg`; the digests taken after the blocks in `anchored` also get a
/// confirmed anchor row and a mirror entry carrying the `.ots` proof bytes.
pub async fn build_pg_with(
    pool: &PgPool,
    blocks: u64,
    digest_after: &[u64],
    anchored: &[u64],
) -> PgBuilt {
    let anchor_store = PgAnchorStore::new(pool.clone());
    let (journal, digests) = (
        PgJournalStore::new(pool.clone()),
        PgDigestStore::new(pool.clone()),
    );
    let (mirror, ids, clock) = (MemoryMirror::new(), PgIds, MemoryClock::default());
    let ledger = create_ledger(&journal, &ids, CreateLedger { name: "l".into() })
        .await
        .expect("ledger");
    let table = CreateTable {
        ledger: ledger.clone(),
        name: "t".into(),
    };
    create_table(&journal, table).await.expect("table");
    let mut built = Vec::new();
    for n in 1..=blocks {
        let block = CommitBlock {
            ledger: ledger.clone(),
            writes: vec![write(n)],
        };
        commit_block(&journal, block).await.expect("block");
        if !digest_after.contains(&n) {
            continue;
        }
        let command = IssueDigest {
            ledger: ledger.clone(),
        };
        let id = issue_digest(&journal, &digests, &clock, &ids, command)
            .await
            .expect("digest");
        let d = digests.get(&ledger, &id).await.expect("get").expect("some");
        let proof = anchored
            .contains(&n)
            .then(|| confirmed_anchor(&ledger, &id, d.root));
        let entry = MirrorEntry {
            ledger: ledger.clone(),
            digest_id: id.clone(),
            tree_size: d.tree_size,
            root: d.root,
            issued_at: d.issued_at.clone(),
            ots: proof.as_ref().map(|(a, _)| match &a.state {
                kyrbeis_anchoring::domain::state::AnchorState::Confirmed {
                    proof_bytes, ..
                } => proof_bytes.clone(),
                _ => unreachable!("confirmed_anchor is confirmed"),
            }),
        };
        mirror.publish(&entry).await.expect("publish");
        if let Some((anchor, _)) = proof {
            anchor_store.save(&anchor, None).await.expect("anchor");
        }
        built.push(BuiltDigest {
            id,
            tree_size: d.tree_size,
            root: d.root,
        });
    }
    let rows = read_rows(pool, &ledger).await;
    PgBuilt {
        ledger,
        digests: built,
        rows,
        mirror,
    }
}

/// seq, document_id, version, canonical_bytes, leaf_hash as stored.
type StoredRow = (i64, String, i64, Vec<u8>, Vec<u8>);

async fn read_rows(pool: &PgPool, ledger: &LedgerId) -> Vec<Row> {
    let sql = "SELECT seq, document_id, version, canonical_bytes, leaf_hash \
               FROM revisions WHERE ledger_id = $1 ORDER BY seq";
    let found: Vec<StoredRow> = sqlx::query_as(sql)
        .bind(ledger.as_str())
        .fetch_all(pool)
        .await
        .expect("rows");
    found
        .into_iter()
        .map(|(seq, document_id, version, bytes, leaf)| Row {
            seq: seq as u64,
            document_id,
            version: version as u64,
            bytes,
            leaf: leaf.as_slice().try_into().expect("32 bytes"),
        })
        .collect()
}

/// Verifies with a clock one hour after the digests, so no anchor is due.
pub async fn verify_built(pool: &PgPool, built: &PgBuilt) -> Report {
    verify_at(pool, built, &MemoryHeaders::new(), "2026-01-01T01:00:00Z").await
}

/// Verifies with the given headers and clock text.
pub async fn verify_at(
    pool: &PgPool,
    built: &PgBuilt,
    headers: &MemoryHeaders,
    now: &str,
) -> Report {
    let (journal, digests) = (
        PgJournalStore::new(pool.clone()),
        PgDigestStore::new(pool.clone()),
    );
    let anchors = PgAnchorStore::new(pool.clone());
    verify_ledger(
        &ReadJournal(&journal),
        &ReadDigests(&digests),
        &ReadAnchors(&anchors),
        &ReadMirror(&built.mirror),
        &ReadHeaders(headers),
        &FixedClock(now.to_string()),
        &built.ledger,
        &VerifyConfig::default(),
    )
    .await
    .expect("verify")
}
