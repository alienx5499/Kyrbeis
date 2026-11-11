//! The production clock: system time as RFC 3339 UTC text.
use kyrbeis_ledger::Clock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Reads the system clock. A clock set before 1970 reads as the epoch.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl SystemClock {
    pub fn epoch_secs(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}

impl Clock for SystemClock {
    fn now(&self) -> String {
        rfc3339_from_epoch(self.epoch_secs())
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` for epoch seconds (proleptic Gregorian, UTC).
pub fn rfc3339_from_epoch(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem / 60) % 60,
        rem % 60
    )
}

/// Days since 1970-01-01 to (year, month, day), after Howard Hinnant's
/// `civil_from_days`.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

impl kyrbeis_sandbox::app::SandboxClock for SystemClock {
    fn now_secs(&self) -> u64 {
        self.epoch_secs()
    }
}

/// Epoch seconds for the loops. The runner reads it, tests move it by hand.
pub trait LoopClock: Send + Sync {
    fn now_secs(&self) -> u64;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemLoopClock;

impl LoopClock for SystemLoopClock {
    fn now_secs(&self) -> u64 {
        SystemClock.epoch_secs()
    }
}

/// A loop clock moved by hand (the fake clock of the loop tests).
#[derive(Debug, Clone, Default)]
pub struct FakeLoopClock(kyrbeis_anchoring::app::memory::clock::ManualClock);

impl FakeLoopClock {
    pub fn new(epoch_secs: u64) -> Self {
        Self(kyrbeis_anchoring::app::memory::clock::ManualClock::new(
            epoch_secs,
        ))
    }
    pub fn advance(&self, secs: u64) {
        self.0.advance(secs);
    }
    pub fn set(&self, epoch_secs: u64) {
        self.0.set(epoch_secs);
    }
}

impl LoopClock for FakeLoopClock {
    fn now_secs(&self) -> u64 {
        self.0.epoch()
    }
}

/// A sandbox clock moved by hand: reads and moves a `FakeLoopClock`.
#[derive(Debug, Clone, Default)]
pub struct FakeSandboxClock(FakeLoopClock);

impl FakeSandboxClock {
    pub fn new(epoch_secs: u64) -> Self {
        Self(FakeLoopClock::new(epoch_secs))
    }
    pub fn advance(&self, secs: u64) {
        self.0.advance(secs);
    }
    pub fn set(&self, epoch_secs: u64) {
        self.0.set(epoch_secs);
    }
}

impl Clock for FakeSandboxClock {
    fn now(&self) -> String {
        rfc3339_from_epoch(self.0.now_secs())
    }
}

impl kyrbeis_sandbox::app::SandboxClock for FakeSandboxClock {
    fn now_secs(&self) -> u64 {
        self.0.now_secs()
    }
}
