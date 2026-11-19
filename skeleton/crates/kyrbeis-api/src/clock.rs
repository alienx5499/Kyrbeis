//! The production clock: system time as RFC 3339 UTC text.
use kyrbeis_anchoring::domain::time::rfc3339_from_epoch;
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
#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Default)]
pub struct FakeLoopClock(kyrbeis_anchoring::app::memory::clock::ManualClock);

#[cfg(feature = "test-support")]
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

#[cfg(feature = "test-support")]
impl LoopClock for FakeLoopClock {
    fn now_secs(&self) -> u64 {
        self.0.epoch()
    }
}

/// A sandbox clock moved by hand: reads and moves a `FakeLoopClock`.
#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Default)]
pub struct FakeSandboxClock(FakeLoopClock);

#[cfg(feature = "test-support")]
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

#[cfg(feature = "test-support")]
impl Clock for FakeSandboxClock {
    fn now(&self) -> String {
        rfc3339_from_epoch(self.0.now_secs())
    }
}

#[cfg(feature = "test-support")]
impl kyrbeis_sandbox::app::SandboxClock for FakeSandboxClock {
    fn now_secs(&self) -> u64 {
        self.0.now_secs()
    }
}
