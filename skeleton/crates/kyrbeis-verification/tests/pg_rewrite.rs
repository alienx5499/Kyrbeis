//! A superuser who rewrites the journal and recomputes the digests is found
//! through the anchors and the mirror; a rewrite inside the protection window
//! is not. Digests sit at tree sizes 2 and 4 over 4 revisions.
//! proves V-THR.1, V-ANC.2, V-ANC.3, V-DMS.2, V2.2
use crate::support::headers::FixedClock;
use crate::support::pg::test_pool;
use crate::support::pg_fixtures::{HEIGHT, anchor_for, headers_with};
use crate::support::pg_ledger::{PgBuilt, build_pg, build_pg_with};
use crate::support::tamper::{purge, tamper};
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::{Hash, MerkleTree};
use kyrbeis_mirror::memory::MemoryMirror;
use kyrbeis_pg::{PgAnchorStore, PgDigestStore, PgJournalStore};
use kyrbeis_verification::app::{
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, verify_ledger,
};
use kyrbeis_verification::domain::{Report, TamperFinding, VerifyConfig};
use sqlx::PgPool;

/// One hour after the digests: both are younger than the 6 hour Window.
const NOW: &str = "2026-01-01T01:00:00Z";

fn sorted(mut v: Vec<TamperFinding>) -> Vec<TamperFinding> {
    v.sort();
    v
}

/// Verifies the stored ledger against an explicit mirror.
async fn verify_with(
    pool: &PgPool,
    built: &PgBuilt,
    mirror: &MemoryMirror,
    headers: &MemoryHeaders,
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
        &ReadMirror(mirror),
        &ReadHeaders(headers),
        &FixedClock(NOW.to_string()),
        &built.ledger,
        &VerifyConfig::default(),
    )
    .await
    .expect("verify")
}

/// Forges every revision (a trailing space keeps the JSON decodable and the
/// columns matching), sets each leaf to the hash of its forged bytes, and
/// rewrites every digest row with the root recomputed over the new leaves.
/// Anchor rows are not touched. Returns the new root per digest, in build order.
async fn rewrite_journal(pool: &PgPool, built: &PgBuilt) -> Vec<Hash> {
    let mut tree = MerkleTree::new();
    let mut forged = Vec::new();
    for row in &built.rows {
        let mut bytes = row.bytes.clone();
        bytes.push(b' ');
        let leaf = leaf_hash(&bytes);
        tree.push(leaf);
        forged.push((row.seq, bytes, leaf));
    }
    let roots: Vec<Hash> = built
        .digests
        .iter()
        .map(|d| tree.root_at(d.tree_size).expect("root"))
        .collect();
    let ledger = built.ledger.as_str().to_string();
    tamper(pool, async |conn| {
        for (seq, bytes, leaf) in &forged {
            let sql = "UPDATE revisions SET canonical_bytes = $3, leaf_hash = $4 \
                       WHERE ledger_id = $1 AND seq = $2";
            sqlx::query(sql)
                .bind(&ledger)
                .bind(*seq as i64)
                .bind(bytes)
                .bind(leaf.as_slice())
                .execute(&mut *conn)
                .await
                .expect("forge revision");
        }
        for (d, root) in built.digests.iter().zip(&roots) {
            let sql = "UPDATE digests SET root = $2 WHERE id = $1";
            sqlx::query(sql)
                .bind(d.id.as_str())
                .bind(root.as_slice())
                .execute(&mut *conn)
                .await
                .expect("rewrite digest");
        }
    })
    .await;
    roots
}

#[tokio::test]
async fn rewrite_journal_and_recompute_digests() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // Digest 2 is anchored (confirmed, block 358391); the later digest 4 is not.
    let built = build_pg_with(&pool, 4, &[2, 4], &[2]).await;
    let (_, message) = anchor_for(built.digests[0].root);
    let headers = headers_with(message);
    let roots = rewrite_journal(&pool, &built).await;
    let empty = MemoryMirror::new();
    let without = verify_with(&pool, &built, &empty, &headers).await;
    let with = verify_with(&pool, &built, &built.mirror, &headers).await;
    purge(&pool, &built.ledger).await;
    // The forged bytes decode, match their columns and hash to the new leaves,
    // and the new roots are recomputed from them, so no revision-level finding
    // and no DigestMismatch arises against the database alone. The kept anchor
    // still proves the old root: AnchorMismatch for digest 2 only. Digest 4 is
    // unanchored and young: nothing.
    let anchor = TamperFinding::AnchorMismatch {
        digest_id: built.digests[0].id.clone(),
        bitcoin_height: HEIGHT,
    };
    assert_eq!(
        without.findings,
        vec![anchor.clone()],
        "{:?}",
        without.findings
    );
    assert!(without.complete(), "{:?}", without.incomplete);
    // The original mirror entries hold the old roots (V-DMS.2): one
    // DigestMismatch per mirrored digest, expected = stored (new) root.
    let mut expected = vec![anchor];
    for (d, root) in built.digests.iter().zip(&roots) {
        expected.push(TamperFinding::DigestMismatch {
            digest_id: d.id.clone(),
            expected_root: *root,
            actual_root: d.root,
        });
    }
    assert_eq!(
        sorted(with.findings.clone()),
        sorted(expected),
        "{:?}",
        with.findings
    );
    assert!(with.complete(), "{:?}", with.incomplete);
}

#[tokio::test]
async fn rewrite_database_and_mirror_inside_window() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // Residual risk: a rewrite made before an anchor is confirmed is not
    // detected. Here no digest has a confirmed anchor and all are younger than
    // the Window, so database and mirror agree with each other and the run is
    // clean and complete. Only a confirmed anchor, once it exists, closes this
    // protection window.
    let built = build_pg(&pool, 4, &[2, 4]).await;
    let roots = rewrite_journal(&pool, &built).await;
    let rewritten = MemoryMirror::new();
    for (d, root) in built.digests.iter().zip(&roots) {
        let issued: (String,) = sqlx::query_as("SELECT issued_at FROM digests WHERE id = $1")
            .bind(d.id.as_str())
            .fetch_one(&pool)
            .await
            .expect("issued_at");
        let entry = MirrorEntry {
            ledger: built.ledger.clone(),
            digest_id: d.id.clone(),
            tree_size: d.tree_size,
            root: *root,
            issued_at: issued.0,
            ots: None,
        };
        rewritten.publish(&entry).await.expect("publish");
    }
    let report = verify_with(&pool, &built, &rewritten, &MemoryHeaders::new()).await;
    purge(&pool, &built.ledger).await;
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    assert!(report.complete(), "{:?}", report.incomplete);
}
