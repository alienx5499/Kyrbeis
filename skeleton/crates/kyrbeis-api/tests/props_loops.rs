// Property 4: loop scheduling.
// proves LOOP-1.1, LOOP-2.1
use kyrbeis_api::clock::{FakeLoopClock, LoopClock};
use kyrbeis_api::loops::due::due;
use kyrbeis_api::loops::runner::{JobFut, LoopState, StepOutcome, step};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn counting_job(count: &Arc<AtomicU64>) -> JobFut {
    let c = Arc::clone(count);
    Box::pin(async move {
        c.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_loops.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // due is true iff there is no last run or now - last >= interval.
    #[test]
    fn due_matches_its_definition(
        last in proptest::option::of(0u64..1_000_000),
        now in 0u64..1_000_000,
        interval in 1u64..100_000,
    ) {
        let expected = match last {
            None => true,
            Some(l) => now >= l && now - l >= interval,
        };
        prop_assert_eq!(due(last, now, interval), expected);
    }

    // Polling once a second, the number of passes is one for the first poll
    // plus one per elapsed interval.
    #[test]
    fn passes_equal_elapsed_intervals(
        start in 0u64..1_000_000,
        interval in 1u64..30,
        seconds in 0u64..300,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let passes = rt.block_on(async {
            let clock = FakeLoopClock::new(start);
            let count = Arc::new(AtomicU64::new(0));
            let mut state = LoopState::default();
            for _ in 0..=seconds {
                let out = step("digest", &mut state, clock.now_secs(), interval, || counting_job(&count)).await;
                prop_assert!(matches!(out, StepOutcome::Done | StepOutcome::NotDue));
                clock.advance(1);
            }
            Ok(count.load(Ordering::SeqCst))
        })?;
        prop_assert_eq!(passes, 1 + seconds / interval);
    }
}
