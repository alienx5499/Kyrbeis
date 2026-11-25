//! `load_tip` against Postgres equals the tip that committed every block itself,
//! and its digest root is the root of the full stored leaf tree, at every size.
//! Needs `DATABASE_URL`, else skips.

use crate::common::{TABLES, arb_blocks, fresh_ledger, put_new, table, test_pool};
use kyrbeis_ledger::domain::journal::{DocumentWrite, LedgerId, LedgerTip, Version};
use kyrbeis_ledger::{JournalStore, MerkleTree};
use kyrbeis_pg::PgJournalStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

async fn setup(pg: &PgJournalStore) -> (LedgerId, LedgerTip) {
    let ledger = fresh_ledger();
    pg.create_ledger(&ledger).await.expect("ledger");
    let mut live = LedgerTip::new(ledger.clone());
    for name in TABLES {
        let event = live.create_table(table(name)).expect("table");
        pg.create_table(&ledger, &table(name), &[event])
            .await
            .expect("store table");
    }
    (ledger, live)
}

/// Loads the tip, checks it and its digest, then commits `writes` on both tips.
async fn step(
    pg: &PgJournalStore,
    ledger: &LedgerId,
    live: &mut LedgerTip,
    writes: &[DocumentWrite],
) -> Result<(), TestCaseError> {
    let mut tip = pg.load_tip(ledger).await.expect("load tip");
    prop_assert_eq!(&tip, &*live);
    let digest = tip.issue_digest("t");
    prop_assert_eq!(&digest, &live.issue_digest("t"));
    if let Ok(d) = digest {
        let leaves = pg.leaf_hashes(ledger, 0..u64::MAX).await.expect("leaves");
        prop_assert_eq!(
            Ok(d.root),
            MerkleTree::from_leaves(leaves).root_at(d.tree_size)
        );
    }
    let got = tip.commit_block(writes);
    prop_assert_eq!(&got, &live.commit_block(writes));
    if let Ok(block) = got {
        pg.append_block(ledger, &block, &block.events)
            .await
            .expect("append");
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_tip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn postgres_tip_matches_live_tip(blocks in arb_blocks(12)) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else { return Ok(()) };
            let pg = PgJournalStore::new(pool);
            let (ledger, mut live) = setup(&pg).await;
            for writes in &blocks {
                step(&pg, &ledger, &mut live, writes).await?;
            }
            step(&pg, &ledger, &mut live, &[]).await
        })?;
    }
}

#[tokio::test]
async fn postgres_tip_matches_live_tip_at_every_size_to_1030() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let pg = PgJournalStore::new(pool);
    let (ledger, mut live) = setup(&pg).await;
    for n in 0..1030u64 {
        // A put of a new document, then an update of it, so versions and documents both grow.
        let mut write = put_new(TABLES[0], n / 2);
        write.expected_version = (n % 2 == 1).then_some(Version(0));
        step(&pg, &ledger, &mut live, &[write])
            .await
            .expect("tip matches");
    }
    step(&pg, &ledger, &mut live, &[])
        .await
        .expect("tip matches");
    assert_eq!(live.next_seq(), 1030);
}
