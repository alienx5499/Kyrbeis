//! The leaf cache answers proofs as the store does and reads each tree size once.
use crate::app_read_scope::{Counting, ledger};
use kyrbeis_ledger::JournalStore;
use kyrbeis_ledger::app::{CachedLeaves, MemoryDigestStore, prove_consistency, prove_inclusion};

#[tokio::test]
async fn cached_proofs_at_one_digest_read_the_hashes_once() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, _, new) = ledger(&s, &d, 6).await;
    let cached = CachedLeaves::new(s.clone(), 4);
    for seq in [1, 3, 5] {
        let hit = prove_inclusion(&cached, &d, &l, seq, &new).await.unwrap();
        let plain = prove_inclusion(&s.inner, &d, &l, seq, &new).await.unwrap();
        assert_eq!(hit, plain);
    }
    assert_eq!(s.seen(), (0, 0, 6), "three proofs, one read of six hashes");
}

#[tokio::test]
async fn cached_leaves_are_kept_apart_by_tree_size() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, old, new) = ledger(&s, &d, 6).await;
    let cached = CachedLeaves::new(s.clone(), 4);
    let plain_new = prove_consistency(&s.inner, &d, &l, &old, &new).await;
    let plain_old = prove_inclusion(&s.inner, &d, &l, 0, &old).await;
    assert_eq!(prove_inclusion(&cached, &d, &l, 0, &old).await, plain_old);
    assert_eq!(
        prove_consistency(&cached, &d, &l, &old, &new).await,
        plain_new
    );
    assert_eq!(prove_inclusion(&cached, &d, &l, 0, &old).await, plain_old);
    assert_eq!(s.seen(), (0, 0, 1 + 6), "size 1 and size 6 each read once");
}

#[tokio::test]
async fn cached_leaves_skip_short_and_offset_reads() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, _, _) = ledger(&s, &d, 6).await;
    let cached = CachedLeaves::new(s.clone(), 4);
    for _ in 0..2 {
        assert_eq!(cached.leaf_hashes(&l, 0..10).await.unwrap().len(), 6);
        assert_eq!(cached.leaf_hashes(&l, 2..4).await.unwrap().len(), 2);
    }
    assert_eq!(s.seen(), (0, 0, 2 * (6 + 2)), "nothing cached past the tip");
}

#[tokio::test]
async fn cached_leaves_keep_at_most_capacity_sizes() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, old, new) = ledger(&s, &d, 6).await;
    let cached = CachedLeaves::new(s.clone(), 1);
    for id in [&new, &old, &new] {
        prove_inclusion(&cached, &d, &l, 0, id).await.unwrap();
    }
    assert_eq!(
        s.seen(),
        (0, 0, 6 + 1 + 6),
        "one entry: size 6 evicted by size 1"
    );
    s.reset();
    prove_inclusion(&cached, &d, &l, 0, &new).await.unwrap();
    assert_eq!(s.seen(), (0, 0, 0), "the newest entry stays");
}
