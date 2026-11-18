// Property 5: a digest pass is idempotent without writes.
// proves LOOP-1.1, LOOP-1.2
use kyrbeis_api::backend::{Backend, LedgerReads, LoopPasses};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::domain::journal::LedgerId;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::json;
use std::collections::BTreeSet;

async fn new_ledger(b: &dyn Backend) -> LedgerId {
    let l = b.create_ledger("books".into()).await.expect("ledger");
    b.create_table(&l, "invoices".into()).await.expect("table");
    l
}

async fn put(b: &dyn Backend, l: &LedgerId, n: u32) {
    let id = uuid::Uuid::new_v4().to_string();
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": id, "op": "put", "data": {"n": n}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(l, req).await.expect("commit");
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_digest_pass.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // Each round commits blocks to some ledgers, then runs a pass. The pass issues exactly
    // one digest per ledger written since its newest digest; an immediate second pass none.
    #[test]
    fn digest_pass_is_idempotent_without_writes(
        ledger_count in 1usize..4,
        rounds in proptest::collection::vec(
            proptest::collection::vec((0usize..4, 1u32..4), 0..6), 1..5),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let w = MemoryWiring::new();
            let mut ledgers = Vec::new();
            for _ in 0..ledger_count {
                ledgers.push(new_ledger(&w).await);
            }
            let mut digests = vec![0usize; ledger_count];
            for round in rounds {
                let mut dirty = BTreeSet::new();
                for (which, blocks) in round {
                    let i = which % ledger_count;
                    for n in 0..blocks {
                        put(&w, &ledgers[i], n).await;
                    }
                    dirty.insert(i);
                }
                let issued = w.digest_pass().await.expect("pass");
                prop_assert_eq!(issued.len(), dirty.len());
                for i in &dirty {
                    digests[*i] += 1;
                }
                let again = w.digest_pass().await.expect("second pass");
                prop_assert!(again.is_empty(), "second pass without writes issued {}", again.len());
                for (i, l) in ledgers.iter().enumerate() {
                    prop_assert_eq!(w.list_digests(l).await.expect("list").len(), digests[i]);
                }
            }
            Ok(())
        })?;
    }
}
