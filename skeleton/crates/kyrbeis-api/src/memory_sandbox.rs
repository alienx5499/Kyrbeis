//! In-memory sandbox side (H5.5): the same `SandboxPart` the Postgres sandbox
//! has, with memory stores, so the sandbox routes run without Postgres. The
//! tamperer only counts its calls and reports one changed row.
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{MemoryDigestStore, MemoryIds, MemoryJournalStore};
use kyrbeis_sandbox::app::{MemorySandboxClock, MemorySandboxRegistry, Tamperer};
use kyrbeis_sandbox::domain::error::SandboxError;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Counts `alter_demo_revision` calls; changes nothing.
#[derive(Debug, Default)]
pub struct MemoryTamperer {
    calls: AtomicU64,
}

impl MemoryTamperer {
    pub fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Tamperer for MemoryTamperer {
    async fn alter_demo_revision(&self, _l: &LedgerId) -> Result<u64, SandboxError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(1)
    }
}

/// Stores, registry, clock and ids of the sandbox side, all in memory.
pub struct MemorySandbox {
    journal: MemoryJournalStore,
    digests: MemoryDigestStore,
    registry: MemorySandboxRegistry,
    tamper: MemoryTamperer,
    clock: MemorySandboxClock,
    ids: MemoryIds,
}

impl MemorySandbox {
    pub fn new() -> Self {
        Self {
            journal: MemoryJournalStore::default(),
            digests: MemoryDigestStore::default(),
            registry: MemorySandboxRegistry::default(),
            tamper: MemoryTamperer::default(),
            clock: MemorySandboxClock::default(),
            ids: MemoryIds::default(),
        }
    }

    pub fn tamper_calls(&self) -> u64 {
        self.tamper.calls()
    }

    pub fn registry(&self) -> MemorySandboxRegistry {
        self.registry.clone()
    }
}

impl Default for MemorySandbox {
    fn default() -> Self {
        Self::new()
    }
}

crate::impl_sandbox_part!(MemorySandbox);

impl crate::memory_wiring::MemoryWiring {
    /// The memory wiring routed with a memory sandbox side.
    pub fn with_sandbox() -> Arc<crate::sandbox_routed::RoutedBackend> {
        Arc::new(crate::sandbox_routed::RoutedBackend::new(
            Arc::new(Self::new()),
            Arc::new(MemorySandbox::new()),
        ))
    }
}
