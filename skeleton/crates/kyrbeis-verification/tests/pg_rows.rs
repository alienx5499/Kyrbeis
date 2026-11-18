//! Deleting anchor rows or digest rows in Postgres is found, with the exact
//! finding sets of the design's threat table. Digests sit at tree sizes 2, 4, 6.
//! proves V-THR.1, V-AMS.1, V-AMS.2, V-DMS.1
use crate::support::pg::test_pool;
use crate::support::pg_ledger::{build_pg_with, verify_at};
use crate::support::tamper::{purge, tamper};
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_verification::domain::TamperFinding;

/// Seven hours after the digests: all are older than the 6 hour Window.
const LATE: &str = "2026-01-01T07:00:00Z";

fn sorted(mut v: Vec<TamperFinding>) -> Vec<TamperFinding> {
    v.sort();
    v
}

#[tokio::test]
async fn delete_anchor_rows() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // Block 358391 holds one merkle root, so at most one digest could pass the real
    // header check. Choice: the headers are empty. The anchors are deleted, so no
    // proof is checked and every digest is expected to be AnchorMissing.
    // Digests 2 and 4 had anchors and carry `.ots` in the mirror (V-AMS.2 and
    // V-AMS.1); digest 6 never had either (V-AMS.1 only).
    let built = build_pg_with(&pool, 6, &[2, 4, 6], &[2, 4]).await;
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| {
        sqlx::query("DELETE FROM anchors WHERE ledger_id = $1")
            .bind(&ledger)
            .execute(&mut *conn)
            .await
            .expect("delete anchors");
    })
    .await;
    let report = verify_at(&pool, &built, &MemoryHeaders::new(), LATE).await;
    purge(&pool, &built.ledger).await;
    let expected: Vec<TamperFinding> = built
        .digests
        .iter()
        .map(|d| TamperFinding::AnchorMissing {
            digest_id: d.id.clone(),
        })
        .collect();
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}

#[tokio::test]
async fn delete_digest_rows() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // Mirror entries carry no `.ots` here, and no digest remains, so no
    // AnchorMissing is expected: only DigestMissing per deleted digest.
    let built = build_pg_with(&pool, 6, &[2, 4, 6], &[]).await;
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| {
        for t in ["anchors", "digests"] {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "DELETE FROM {t} WHERE ledger_id = $1"
            )))
            .bind(&ledger)
            .execute(&mut *conn)
            .await
            .expect("delete rows");
        }
    })
    .await;
    let report = verify_at(&pool, &built, &MemoryHeaders::new(), LATE).await;
    purge(&pool, &built.ledger).await;
    let expected: Vec<TamperFinding> = built
        .digests
        .iter()
        .map(|d| TamperFinding::DigestMissing {
            tree_size: d.tree_size,
        })
        .collect();
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}
