//! Pure verification rules: values in, report out, with no IO.

pub mod anchors;
pub mod config;
pub mod digests;
pub mod finding;
pub mod inputs;
pub mod report;
pub mod revisions;
pub mod verify;
pub mod window;

pub use config::VerifyConfig;
pub use finding::{IncompleteCheck, IncompleteReason, TamperFinding};
pub use inputs::{HeaderOutcome, VerificationInputs};
pub use report::Report;
pub use verify::{VerifyDomainError, verify};
