// In-memory adapters for the ports. Declarations and re-exports only.
mod digests;
mod journal;
mod support;

pub use digests::MemoryDigestStore;
pub use journal::MemoryJournalStore;
pub(super) use support::lock;
pub use support::{MemoryClock, MemoryIds};
