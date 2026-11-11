// Per-client rolling-hour limiter (S6): at most 5 admitted requests per key.
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;

pub const WINDOW_SECS: u64 = 3600;
pub const PER_KEY_LIMIT: usize = 5;
pub const MAX_KEYS: usize = 10_000;

#[derive(Debug)]
pub struct RateLimiter {
    entries: HashMap<IpAddr, VecDeque<u64>>,
    max_keys: usize,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::with_max_keys(MAX_KEYS)
    }

    pub fn with_max_keys(max_keys: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_keys,
        }
    }

    pub fn key_count(&self) -> usize {
        self.entries.len()
    }

    pub fn max_timestamps_per_key(&self) -> usize {
        self.entries.values().map(VecDeque::len).max().unwrap_or(0)
    }

    /// Records and returns true when the client may proceed; refusals are not recorded.
    pub fn admit(&mut self, ip: IpAddr, now_secs: u64) -> bool {
        let key = key_of(ip);
        if !self.entries.contains_key(&key) && self.entries.len() >= self.max_keys {
            self.sweep(now_secs);
            if self.entries.len() >= self.max_keys {
                return false;
            }
        }
        let times = self.entries.entry(key).or_default();
        prune(times, now_secs);
        if times.len() >= PER_KEY_LIMIT {
            return false;
        }
        times.push_back(now_secs);
        true
    }

    fn sweep(&mut self, now_secs: u64) {
        self.entries.retain(|_, times| {
            prune(times, now_secs);
            !times.is_empty()
        });
    }
}

fn prune(times: &mut VecDeque<u64>, now_secs: u64) {
    while times
        .front()
        .is_some_and(|t| now_secs.saturating_sub(*t) >= WINDOW_SECS)
    {
        times.pop_front();
    }
}

fn key_of(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(_) => ip,
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) & !((1u128 << 64) - 1)).into()),
    }
}
