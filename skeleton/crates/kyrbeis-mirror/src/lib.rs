//! Public mirror adapters for Kyrbeis digests and anchor receipts.
//!
//! Pure part: `error`, `ledger_name`, `codec`, `decide`. Adapter part:
//! `memory`, `dir`, `fs_atomic`, and, behind the `http` feature, `git`,
//! `git_config`, `secret`.
//!
//! # What the mirror does not do
//!
//! Kyrbeis detects tampering; it does not prevent it. The mirror keeps
//! digests and anchor receipts outside the database, so deleting records
//! inside the database can be noticed. Without a mirror, such a deletion
//! could pass without being detected.
//!
//! The mirror helps detect deleted digests only while a party other than
//! the operator keeps its history. If the operator controls every copy,
//! the operator can rewrite the mirror too.

pub mod codec;
pub mod decide;
pub mod dir;
pub mod error;
pub mod fs_atomic;
pub mod ledger_name;
pub mod memory;

#[cfg(feature = "http")]
pub mod git;
#[cfg(feature = "http")]
pub mod git_api;
#[cfg(feature = "http")]
pub mod git_config;
#[cfg(feature = "http")]
pub mod secret;
