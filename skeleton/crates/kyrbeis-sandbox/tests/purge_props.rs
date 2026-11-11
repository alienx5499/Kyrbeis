// Property 3: purge removes exactly the oldest expired ledgers.
// proves S7.1, S7.2, S7.3
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_sandbox::app::{
    MemorySandboxClock, MemorySandboxRegistry, SandboxRegistry, purge_expired_sandboxes,
};
use kyrbeis_sandbox::domain::notice::{PURGE_BATCH, TTL_SECS};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/purge_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn id(i: usize) -> LedgerId {
    LedgerId::new(format!("sandbox-{i}"))
}

proptest! {
    #![proptest_config(config())]
    #[test]
    fn purge_removes_exactly_the_oldest_expired(
        times in prop::collection::vec(0u64..300_000, 0..260),
        now in 0u64..400_000,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let registry = MemorySandboxRegistry::default();
        let clock = MemorySandboxClock::new(now);
        rt.block_on(async {
            for (i, t) in times.iter().enumerate() {
                registry.record(&id(i), *t).await.unwrap();
            }
            purge_expired_sandboxes(&registry, &clock).await.unwrap();
        });
        let cutoff = now.saturating_sub(TTL_SECS);
        let mut expired: Vec<usize> = (0..times.len()).filter(|&i| times[i] < cutoff).collect();
        expired.sort_by_key(|&i| times[i]);
        expired.truncate(PURGE_BATCH as usize);
        let kept: Vec<LedgerId> = (0..times.len())
            .filter(|i| !expired.contains(i))
            .map(id)
            .collect();
        prop_assert_eq!(registry.ids(), kept);
        for (i, t) in times.iter().enumerate() {
            if *t >= cutoff {
                prop_assert!(registry.ids().contains(&id(i)));
            }
        }
    }
}
