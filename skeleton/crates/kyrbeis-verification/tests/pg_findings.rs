//! T14: every tamper is a named finding, and a finding's two values differ.
//! (A separate module from `pg_revisions` to keep both files under the line limit.)
//! proves T14.1, T14.2, T14.3, T14.4
use crate::support::pg::test_pool;
use crate::support::pg_ledger::{PgBuilt, build_pg, document_id, verify_built};
use crate::support::tamper::{purge, tamper};
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::domain::journal::RevisionSeq;
use kyrbeis_verification::domain::TamperFinding;
use sqlx::PgConnection;

const K: u64 = 3;
const TOTAL: u64 = 6;

/// Inserts a well-formed row at `K` inside the range of the digest at size 4, and
/// renumbers the later rows by one (the in-range insert of the tamper hunt).
async fn insert_in_range(conn: &mut PgConnection, ledger: &str) {
    let forged = serde_json::json!({
        "seq": K, "table": "t", "document_id": document_id(255), "version": 0, "op": "put",
    })
    .to_string()
    .into_bytes();
    for s in (K..TOTAL).rev() {
        let sql = "UPDATE revisions SET seq = $3 WHERE ledger_id = $1 AND seq = $2";
        let q = sqlx::query(sql)
            .bind(ledger)
            .bind(s as i64)
            .bind(s as i64 + 1);
        q.execute(&mut *conn).await.expect("renumber");
    }
    let sql = "INSERT INTO revisions (ledger_id, seq, block_height, table_name, document_id, \
               version, deleted, canonical_bytes, leaf_hash) \
               SELECT ledger_id, $2, block_height, table_name, $3, 0, false, $4, $5 \
               FROM revisions WHERE ledger_id = $1 AND seq = $6";
    sqlx::query(sql)
        .bind(ledger)
        .bind(K as i64)
        .bind(document_id(255))
        .bind(&forged)
        .bind(leaf_hash(&forged).as_slice())
        .bind(K as i64 + 1)
        .execute(&mut *conn)
        .await
        .expect("insert");
}

fn seqs_of(findings: &[TamperFinding], pick: fn(&TamperFinding) -> Option<u64>) -> Vec<u64> {
    findings.iter().filter_map(pick).collect()
}

fn injected(f: &TamperFinding) -> Option<u64> {
    match f {
        TamperFinding::RevisionInjected { seq } => Some(seq.0),
        _ => None,
    }
}

fn altered(f: &TamperFinding) -> Option<u64> {
    match f {
        TamperFinding::RevisionAltered { seq, .. } => Some(seq.0),
        _ => None,
    }
}

#[tokio::test]
async fn injected_revision_is_reported_as_injected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| insert_in_range(conn, &ledger).await).await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    assert_eq!(
        seqs_of(&report.findings, injected),
        vec![K],
        "{:?}",
        report.findings
    );
    assert!(
        !seqs_of(&report.findings, altered).contains(&K),
        "{:?}",
        report.findings
    );
}

/// Equal pairs allowed only for the two causes recorded in the Task_Report:
/// `altered_columns`: the stored leaf is right for the bytes and a column disagrees with
/// the bytes (the leaf covers bytes only). `digest_above`: fewer rows than `tree_size`,
/// so no root can be rebuilt.
fn assert_differ(
    attack: &str,
    built: &PgBuilt,
    f: &[TamperFinding],
    altered_columns: &[u64],
    digest_above: u64,
) {
    for finding in f {
        match finding {
            TamperFinding::RevisionAltered {
                seq,
                expected_leaf,
                actual_leaf,
                ..
            } => {
                let exempt = altered_columns.contains(&seq.0);
                assert!(
                    exempt || expected_leaf != actual_leaf,
                    "{attack}: equal leaves at {seq:?}: {f:?}"
                );
            }
            TamperFinding::DigestMismatch {
                digest_id,
                expected_root,
                actual_root,
            } => {
                let size = built
                    .digests
                    .iter()
                    .find(|d| &d.id == digest_id)
                    .map(|d| d.tree_size);
                let exempt = size.is_some_and(|s| s > digest_above);
                assert!(
                    exempt || expected_root != actual_root,
                    "{attack}: equal roots for {digest_id:?}: {f:?}"
                );
            }
            _ => {}
        }
    }
}

#[tokio::test]
async fn finding_fields_show_the_difference() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // edit: both pairs must differ, no exemption.
    let b = build_pg(&pool, TOTAL, &[2, 4]).await;
    let l = b.ledger.as_str().to_string();
    let forged = [b.rows[K as usize].bytes.clone(), b" ".to_vec()].concat();
    tamper(&pool, async |c| {
        let sql = "UPDATE revisions SET canonical_bytes = $3 WHERE ledger_id = $1 AND seq = $2";
        sqlx::query(sql)
            .bind(&l)
            .bind(K as i64)
            .bind(&forged)
            .execute(&mut *c)
            .await
            .expect("e");
    })
    .await;
    let r = verify_built(&pool, &b).await;
    purge(&pool, &b.ledger).await;
    assert_differ("edit", &b, &r.findings, &[], u64::MAX);
    // delete: digests larger than K cannot be rebuilt.
    let b = build_pg(&pool, TOTAL, &[2, 4]).await;
    let l = b.ledger.as_str().to_string();
    tamper(&pool, async |c| {
        let sql = "DELETE FROM revisions WHERE ledger_id = $1 AND seq = $2";
        sqlx::query(sql)
            .bind(&l)
            .bind(K as i64)
            .execute(&mut *c)
            .await
            .expect("d");
    })
    .await;
    let r = verify_built(&pool, &b).await;
    purge(&pool, &b.ledger).await;
    assert_differ("delete", &b, &r.findings, &[], K);
    // reorder: swap two seq columns; the bytes still claim the old seq.
    let b = build_pg(&pool, TOTAL, &[2, 4]).await;
    let l = b.ledger.as_str().to_string();
    tamper(&pool, async |c| {
        for (from, to) in [(K, 99), (K + 1, K), (99, K + 1)] {
            let sql = "UPDATE revisions SET seq = $3 WHERE ledger_id = $1 AND seq = $2";
            sqlx::query(sql)
                .bind(&l)
                .bind(from as i64)
                .bind(to as i64)
                .execute(&mut *c)
                .await
                .expect("s");
        }
    })
    .await;
    let r = verify_built(&pool, &b).await;
    purge(&pool, &b.ledger).await;
    assert_differ("reorder", &b, &r.findings, &[K, K + 1], u64::MAX);
    // in-range insert: the renumbered rows keep their bytes.
    let b = build_pg(&pool, TOTAL, &[2, 4]).await;
    let l = b.ledger.as_str().to_string();
    tamper(&pool, async |c| insert_in_range(c, &l).await).await;
    let r = verify_built(&pool, &b).await;
    purge(&pool, &b.ledger).await;
    let shifted: Vec<u64> = (K + 1..=TOTAL).collect();
    assert_differ("insert", &b, &r.findings, &shifted, u64::MAX);
    // change a digest root.
    let b = build_pg(&pool, TOTAL, &[2, 4]).await;
    let l = b.ledger.as_str().to_string();
    tamper(&pool, async |c| {
        let sql = "UPDATE digests SET root = $3 WHERE ledger_id = $1 AND tree_size = $2";
        sqlx::query(sql)
            .bind(&l)
            .bind(4_i64)
            .bind([7u8; 32].as_slice())
            .execute(&mut *c)
            .await
            .expect("g");
    })
    .await;
    let r = verify_built(&pool, &b).await;
    purge(&pool, &b.ledger).await;
    assert_differ("digest", &b, &r.findings, &[], u64::MAX);
}

/// A stored `document_id` that is not a lowercase UUID, on the row at `K`.
async fn make_undecodable(pool: &sqlx::PgPool, ledger: &str) {
    tamper(pool, async |c| {
        let sql =
            "UPDATE revisions SET document_id = 'NOT-A-UUID' WHERE ledger_id = $1 AND seq = $2";
        sqlx::query(sql)
            .bind(ledger)
            .bind(K as i64)
            .execute(&mut *c)
            .await
            .expect("bad id");
    })
    .await;
}

#[tokio::test]
async fn undecodable_row_is_a_named_finding() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    make_undecodable(&pool, built.ledger.as_str()).await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    let named = TamperFinding::RevisionUndecodable {
        seq: RevisionSeq(K),
    };
    assert!(report.findings.contains(&named), "{:?}", report.findings);
    // Roots are still checked: the digest over the row cannot be confirmed; the digest
    // below it is. No revision_missing is invented for the row.
    let sizes: Vec<u64> = report
        .findings
        .iter()
        .filter_map(|f| match f {
            TamperFinding::DigestMismatch { digest_id, .. } => built
                .digests
                .iter()
                .find(|d| &d.id == digest_id)
                .map(|d| d.tree_size),
            _ => None,
        })
        .collect();
    assert_eq!(sizes, vec![4], "{:?}", report.findings);
    assert!(
        !report
            .findings
            .iter()
            .any(|f| matches!(f, TamperFinding::RevisionMissing { .. }))
    );
    // The pair of the digest finding is exempt (no root can be rebuilt); nothing else differs.
    assert_differ("undecodable", &built, &report.findings, &[], K);
}
