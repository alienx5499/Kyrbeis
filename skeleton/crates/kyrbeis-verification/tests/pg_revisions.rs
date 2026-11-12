//! Attacks on journal rows in Postgres are found, with the exact finding sets of
//! the design's threat table. Digests sit at tree sizes 2 and 4 over 6 revisions.
//! proves V-THR.1, V-ALT.1, V-GAP.1, V-GAP.2, V-DIG.2, V-DIG.3, V-TIP.1
use crate::support::pg::test_pool;
use crate::support::pg_ledger::{PgBuilt, Row, build_pg, document_id, verify_built};
use crate::support::tamper::{purge, tamper};
use kyrbeis_hash::leaf_hash;
use kyrbeis_ledger::domain::journal::{DocumentId, RevisionSeq, TableName, Version};
use kyrbeis_ledger::{Hash, MerkleTree};
use kyrbeis_verification::domain::TamperFinding;

const K: u64 = 3;
const TOTAL: u64 = 6;

fn altered(row: &Row, seq: u64, expected: Hash, actual: Hash) -> TamperFinding {
    TamperFinding::RevisionAltered {
        seq: RevisionSeq(seq),
        table: TableName::new("t").expect("table"),
        document_id: DocumentId::new(&row.document_id).expect("doc"),
        version: Version(row.version),
        expected_leaf: expected,
        actual_leaf: actual,
    }
}

/// `DigestMismatch` for every digest with `tree_size > above`, the expected
/// root taken from `leaves` (the leaves recomputed from the stored rows).
fn mismatches(built: &PgBuilt, above: u64, leaves: Option<&[Hash]>) -> Vec<TamperFinding> {
    let mut tree = MerkleTree::new();
    for leaf in leaves.unwrap_or_default() {
        tree.push(*leaf);
    }
    built
        .digests
        .iter()
        .filter(|d| d.tree_size > above)
        .map(|d| TamperFinding::DigestMismatch {
            digest_id: d.id.clone(),
            expected_root: match leaves {
                Some(_) => tree.root_at(d.tree_size).expect("root"),
                None => d.root,
            },
            actual_root: d.root,
        })
        .collect()
}

fn sorted(mut v: Vec<TamperFinding>) -> Vec<TamperFinding> {
    v.sort();
    v
}

#[tokio::test]
async fn edit_one_revision_data() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    let row = &built.rows[K as usize];
    let mut forged = row.bytes.clone();
    forged.push(b' ');
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| {
        let sql = "UPDATE revisions SET canonical_bytes = $3 WHERE ledger_id = $1 AND seq = $2";
        sqlx::query(sql)
            .bind(&ledger)
            .bind(K as i64)
            .bind(&forged)
            .execute(&mut *conn)
            .await
            .expect("edit");
    })
    .await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    let mut leaves: Vec<Hash> = built.rows.iter().map(|r| r.leaf).collect();
    leaves[K as usize] = leaf_hash(&forged);
    let mut expected = vec![altered(row, K, leaf_hash(&forged), row.leaf)];
    expected.extend(mismatches(&built, K, Some(&leaves)));
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}

#[tokio::test]
async fn delete_revision_in_middle() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| {
        let sql = "DELETE FROM revisions WHERE ledger_id = $1 AND seq = $2";
        sqlx::query(sql)
            .bind(&ledger)
            .bind(K as i64)
            .execute(&mut *conn)
            .await
            .expect("delete");
    })
    .await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    // No root can be rebuilt past the gap, so expected and actual are both stored.
    let mut expected = vec![TamperFinding::RevisionMissing {
        seq: RevisionSeq(K),
    }];
    expected.extend(mismatches(&built, K, None));
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}

#[tokio::test]
async fn insert_revision_in_middle() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    let ledger = built.ledger.as_str().to_string();
    let forged_doc = document_id(255);
    let forged = serde_json::json!({
        "seq": K, "table": "t", "document_id": forged_doc, "version": 0, "op": "put",
    })
    .to_string()
    .into_bytes();
    let forged_leaf = leaf_hash(&forged);
    tamper(&pool, async |conn| {
        for s in (K..TOTAL).rev() {
            let sql = "UPDATE revisions SET seq = $3 WHERE ledger_id = $1 AND seq = $2";
            sqlx::query(sql)
                .bind(&ledger)
                .bind(s as i64)
                .bind(s as i64 + 1)
                .execute(&mut *conn)
                .await
                .expect("renumber");
        }
        let sql = "INSERT INTO revisions (ledger_id, seq, block_height, table_name, document_id, \
                   version, deleted, canonical_bytes, leaf_hash) \
                   SELECT ledger_id, $2, block_height, table_name, $3, 0, false, $4, $5 \
                   FROM revisions WHERE ledger_id = $1 AND seq = $6";
        sqlx::query(sql)
            .bind(&ledger)
            .bind(K as i64)
            .bind(&forged_doc)
            .bind(&forged)
            .bind(forged_leaf.as_slice())
            .bind(K as i64 + 1)
            .execute(&mut *conn)
            .await
            .expect("insert");
    })
    .await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    let mut leaves: Vec<Hash> = built.rows.iter().map(|r| r.leaf).collect();
    leaves.insert(K as usize, forged_leaf);
    let mut expected = vec![TamperFinding::RevisionInjected {
        seq: RevisionSeq(K),
    }];
    for row in &built.rows[K as usize..] {
        expected.push(altered(row, row.seq + 1, row.leaf, row.leaf));
    }
    expected.extend(mismatches(&built, K, Some(&leaves)));
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}

#[tokio::test]
async fn cut_newest_revisions_off_tail() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let built = build_pg(&pool, TOTAL, &[2, 4]).await;
    // Cut below the first digest: a good older digest would make the run also
    // name the lowest seq the newer digest alone covers (V-GAP.4).
    let m: u64 = 1;
    let ledger = built.ledger.as_str().to_string();
    tamper(&pool, async |conn| {
        let sql = "DELETE FROM revisions WHERE ledger_id = $1 AND seq >= $2";
        sqlx::query(sql)
            .bind(&ledger)
            .bind(m as i64)
            .execute(&mut *conn)
            .await
            .expect("cut");
    })
    .await;
    let report = verify_built(&pool, &built).await;
    purge(&pool, &built.ledger).await;
    let mut expected = vec![TamperFinding::TipRegressed {
        mirrored_size: 4,
        stored_size: m,
    }];
    expected.extend(mismatches(&built, m, None));
    assert_eq!(
        sorted(report.findings.clone()),
        sorted(expected),
        "{:?}",
        report.findings
    );
    assert!(report.complete(), "{:?}", report.incomplete);
}
