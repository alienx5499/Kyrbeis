//! Helpers shared by the test suites of the workspace crates. Only ever a
//! dev-dependency; nothing here is part of a shipped binary.
pub mod layering;
pub mod require_db;

#[cfg(feature = "http")]
pub mod http_stub;
