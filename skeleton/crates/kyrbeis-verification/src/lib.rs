//! Verification of a ledger: recompute digests from stored revisions and
//! compare them with stored digests, anchors and the public mirror.
//!
//! A tamper finding names exactly where history no longer matches. An anchor
//! protects history once confirmed: after that, history cannot be rewritten
//! without being detected.
//! Until then, the protection window is open. Kyrbeis detects tampering; it
//! does not prevent it, and a clean report only says nothing differs.
//!
//! The domain layer is pure: no IO and no async. The app layer reads through
//! ports and writes nothing.

pub mod app;
pub mod domain;
