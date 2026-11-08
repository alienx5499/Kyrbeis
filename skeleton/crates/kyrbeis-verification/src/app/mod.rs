//! Read-only verification service: collects inputs through ports, then runs
//! the domain rules. It never writes.
pub mod collect;
pub mod error;
pub mod ports;
pub mod readonly;
pub mod run;

pub use error::VerifyError;
pub use ports::{AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead};
pub use readonly::{ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror};

pub use collect::collect_inputs;
pub use run::verify_ledger;
