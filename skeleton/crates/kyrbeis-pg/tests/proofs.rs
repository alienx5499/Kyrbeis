//! Proofs over Postgres (PGJ-20.4): inclusion and consistency proofs computed
//! by the ledger crate from revisions stored in Postgres must verify against
//! the stored digest roots. Database tests skip when `DATABASE_URL` is unset.
use crate::common::{fresh_ledger, put_new, test_pool};
use kyrbeis_ledger::domain::journal::{DigestId, DocumentWrite, LedgerId, Version};
use kyrbeis_ledger::{
    AppError, CommitBlock, CreateTable, DigestStore, IdGenerator, IssueDigest, JournalStore,
    MemoryClock, commit_block, create_table, get_digest, issue_digest, prove_consistency,
    prove_inclusion, verify_consistency, verify_inclusion,
};
use kyrbeis_pg::{PgDigestStore, PgJournalStore};
use std::sync::atomic::{AtomicU64, Ordering};

struct Ids {
    ledger: LedgerId,
    digests: AtomicU64,
}

impl IdGenerator for Ids {
    fn ledger_id(&self) -> LedgerId {
        self.ledger.clone()
    }
    fn digest_id(&self) -> DigestId {
        let n = self.digests.fetch_add(1, Ordering::SeqCst) + 1;
        DigestId::new(format!("{}-d{n}", self.ledger.as_str()))
    }
}

fn update(table_name: &str, n: u64, version: u64) -> DocumentWrite {
    DocumentWrite {
        expected_version: Some(Version(version)),
        ..put_new(table_name, n)
    }
}

/// A ledger with three digests, of tree sizes 3, 7 and 8.
async fn seeded(store: &PgJournalStore, digests: &PgDigestStore) -> (LedgerId, Vec<DigestId>) {
    let ledger = fresh_ledger();
    store.create_ledger(&ledger).await.expect("create ledger");
    create_table(
        store,
        CreateTable {
            ledger: ledger.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("create table");
    let (clock, ids) = (
        MemoryClock::default(),
        Ids {
            ledger: ledger.clone(),
            digests: AtomicU64::new(0),
        },
    );
    let batches: [Vec<DocumentWrite>; 3] = [
        (0..3).map(|n| put_new("invoices", n)).collect(),
        (3..7).map(|n| put_new("invoices", n)).collect(),
        vec![update("invoices", 0, 0)],
    ];
    let mut issued = Vec::new();
    for writes in batches {
        commit_block(
            store,
            CommitBlock {
                ledger: ledger.clone(),
                writes,
            },
        )
        .await
        .expect("commit block");
        let id = issue_digest(
            store,
            digests,
            &clock,
            &ids,
            IssueDigest {
                ledger: ledger.clone(),
            },
        )
        .await
        .expect("issue digest");
        issued.push(id);
    }
    (ledger, issued)
}

// proves PGJ-20.4
#[tokio::test]
async fn inclusion_proofs_from_postgres_verify_against_digest_roots() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, digests) = (PgJournalStore::new(pool.clone()), PgDigestStore::new(pool));
    let (ledger, ids) = seeded(&store, &digests).await;
    let mut sizes = Vec::new();
    for id in &ids {
        let digest = get_digest(&digests, &ledger, id).await.expect("get digest");
        sizes.push(digest.tree_size);
        for seq in 0..digest.tree_size {
            let (proof, leaf) = prove_inclusion(&store, &digests, &ledger, seq, id)
                .await
                .expect("prove inclusion");
            assert!(
                verify_inclusion(&leaf, &proof, &digest.root),
                "seq {seq} in {id:?}"
            );
            let mut wrong = leaf;
            wrong[0] ^= 1;
            assert!(
                !verify_inclusion(&wrong, &proof, &digest.root),
                "tampered leaf accepted"
            );
        }
        let past_end = prove_inclusion(&store, &digests, &ledger, digest.tree_size, id).await;
        assert_eq!(past_end, Err(AppError::ProofOutOfRange));
    }
    assert_eq!(sizes, vec![3, 7, 8]);
}

// proves PGJ-20.4
#[tokio::test]
async fn consistency_proofs_from_postgres_verify_between_every_digest_pair() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, digests) = (PgJournalStore::new(pool.clone()), PgDigestStore::new(pool));
    let (ledger, ids) = seeded(&store, &digests).await;
    for (i, old_id) in ids.iter().enumerate() {
        let old = get_digest(&digests, &ledger, old_id)
            .await
            .expect("old digest");
        for new_id in &ids[i..] {
            let new = get_digest(&digests, &ledger, new_id)
                .await
                .expect("new digest");
            let proof = prove_consistency(&store, &digests, &ledger, old_id, new_id)
                .await
                .expect("prove consistency");
            assert!(
                verify_consistency(&old.root, &new.root, &proof),
                "{old_id:?} to {new_id:?}"
            );
        }
    }
    let (first, last) = (&ids[0], &ids[2]);
    let reversed = prove_consistency(&store, &digests, &ledger, last, first).await;
    assert_eq!(reversed, Err(AppError::ProofOutOfRange));
    let (old, new) = (
        get_digest(&digests, &ledger, first).await.expect("old"),
        get_digest(&digests, &ledger, last).await.expect("new"),
    );
    let proof = prove_consistency(&store, &digests, &ledger, first, last)
        .await
        .expect("proof");
    let mut wrong = old.root;
    wrong[0] ^= 1;
    assert!(
        !verify_consistency(&wrong, &new.root, &proof),
        "wrong old root accepted"
    );
}

// proves PGJ-20.4
#[tokio::test]
async fn proofs_for_an_unknown_digest_are_refused() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, digests) = (PgJournalStore::new(pool.clone()), PgDigestStore::new(pool));
    let (ledger, ids) = seeded(&store, &digests).await;
    let missing = DigestId::new(format!("{}-nope", ledger.as_str()));
    assert!(
        prove_inclusion(&store, &digests, &ledger, 0, &missing)
            .await
            .is_err()
    );
    assert!(
        prove_consistency(&store, &digests, &ledger, &ids[0], &missing)
            .await
            .is_err()
    );
    assert!(digests.list(&ledger).await.expect("list").len() == 3);
}

// Proofs read the hash column alone: it must equal the hashes of the full rows.
#[tokio::test]
async fn leaf_hashes_equal_the_hashes_of_full_rows() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, digests) = (PgJournalStore::new(pool.clone()), PgDigestStore::new(pool));
    let (ledger, _) = seeded(&store, &digests).await;
    for range in [0..u64::MAX, 2..5, 7..100, 0..0] {
        let rows = store.revisions(&ledger, range.clone()).await.expect("rows");
        let full: Vec<_> = rows.iter().map(|r| r.leaf_hash).collect();
        let hashes = store
            .leaf_hashes(&ledger, range.clone())
            .await
            .expect("hashes");
        assert_eq!(hashes, full, "range {range:?}");
    }
    let unknown = fresh_ledger();
    assert_eq!(
        store.leaf_hashes(&unknown, 0..1).await,
        Err(AppError::UnknownLedger)
    );
}
