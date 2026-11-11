//! Rate limiter against a rolling-window model.
use kyrbeis_sandbox::domain::rate_limit::{MAX_KEYS, RateLimiter};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::collections::HashMap;
use std::net::IpAddr;

const WINDOW: u64 = 3600;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/rate_limit.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// Three IPv4 addresses, then IPv6 addresses: two share a /64, two do not.
fn pool() -> Vec<IpAddr> {
    [
        "10.0.0.1",
        "10.0.0.2",
        "192.168.1.1",
        "2001:db8:1:2::1",
        "2001:db8:1:2:ffff:ffff:ffff:ffff",
        "2001:db8:1:3::1",
        "2001:db8:9:2::1",
    ]
    .iter()
    .map(|s| s.parse().unwrap())
    .collect()
}

fn key_of(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => {
            let masked = u128::from(v6) & !((1u128 << 64) - 1);
            IpAddr::V6(masked.into())
        }
    }
}

fn live(times: &[u64], now: u64) -> usize {
    times
        .iter()
        .filter(|t| now.saturating_sub(**t) < WINDOW)
        .count()
}

proptest! {
    #![proptest_config(config())]

    // proves S6.1, S6.2, S6.4
    #[test]
    fn admit_matches_rolling_window_model(
        max_keys in 1usize..=4,
        steps in proptest::collection::vec((0usize..7, 0u64..1500), 0..80),
    ) {
        let ips = pool();
        let mut limiter = RateLimiter::with_max_keys(max_keys);
        let mut model: HashMap<IpAddr, Vec<u64>> = HashMap::new();
        let mut now = 1_000_000u64;
        for (idx, delta) in steps {
            now += delta;
            let key = key_of(ips[idx]);
            let live_keys = model.values().filter(|v| live(v, now) > 0).count();
            let own = model.get(&key).map_or(0, |v| live(v, now));
            let expected = if own > 0 {
                own < 5
            } else {
                live_keys < max_keys
            };
            let got = limiter.admit(ips[idx], now);
            prop_assert_eq!(got, expected, "ip {} at {}", ips[idx], now);
            if expected {
                model.entry(key).or_default().push(now);
            }
            prop_assert!(limiter.key_count() <= max_keys);
            prop_assert!(limiter.max_timestamps_per_key() <= 5);
        }
    }

    // proves S6.1, S6.2
    #[test]
    fn window_boundary_is_exclusive(start in 0u64..1_000_000) {
        let ip: IpAddr = "10.1.1.1".parse().unwrap();
        let mut limiter = RateLimiter::new();
        for _ in 0..5 {
            prop_assert!(limiter.admit(ip, start));
        }
        prop_assert!(!limiter.admit(ip, start));
        prop_assert!(!limiter.admit(ip, start + WINDOW - 1));
        prop_assert!(limiter.admit(ip, start + WINDOW));
    }
}

// proves S6.4
#[test]
fn default_cap_is_ten_thousand() {
    assert_eq!(MAX_KEYS, 10_000);
    let mut limiter = RateLimiter::new();
    for n in 0..MAX_KEYS as u32 {
        let ip = IpAddr::from(n.to_be_bytes());
        assert!(limiter.admit(ip, 0));
    }
    assert!(!limiter.admit("1.2.3.4".parse().unwrap(), 10));
    assert!(limiter.admit("1.2.3.4".parse().unwrap(), WINDOW));
    assert!(limiter.key_count() <= MAX_KEYS);
}
