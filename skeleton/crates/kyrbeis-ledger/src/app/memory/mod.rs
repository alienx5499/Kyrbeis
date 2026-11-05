// In-memory adapters for the ports. Declarations and re-exports only.
mod digests;
mod journal;
mod support;

pub use digests::MemoryDigestStore;
pub use journal::MemoryJournalStore;
pub use support::{MemoryClock, MemoryIds};
