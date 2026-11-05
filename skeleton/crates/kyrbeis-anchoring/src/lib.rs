//! Anchoring of ledger digests through OpenTimestamps.
//!
//! Every anchor is a public Bitcoin timestamp of a digest. An anchor is
//! pending until it is confirmed, and its anchor height is the Bitcoin block
//! height of confirmation.
//!
//! Once an anchor is confirmed, history cannot be rewritten without being
//! detected. A pending anchor gives no such protection. The protection
//! window lasts until the first anchor that covers a revision is confirmed.
//! Kyrbeis detects tampering; it does not prevent it.
//!
//! Confirmation depends on the Headers_Port (`BitcoinHeaders`), whose real
//! sources come later.
//!
//! Limit: Requested anchors stay unacknowledged, so a backlog held back by
//! the submission gap can fill the `poll_limit` window.

pub mod app;
pub mod domain;
