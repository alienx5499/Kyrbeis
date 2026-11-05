//! OpenTimestamps proof parsing, verification and calendar access.
//!
//! This crate turns a digest's OpenTimestamps proof into an anchor height.
//! An anchor is pending until its proof is confirmed against a Bitcoin block.
//!
//! Once an anchor is confirmed, history cannot be rewritten without being
//! detected. A pending anchor gives no such protection. The protection
//! window lasts until the first anchor that covers a revision is confirmed.
//! Kyrbeis detects tampering; it does not prevent it.
//!
//! Confirmation depends on the Headers_Port (`BitcoinHeaders`), whose real
//! sources come later.

pub mod calendar;
#[cfg(feature = "http")]
pub mod client;
pub mod error;
pub mod limits;
pub mod parse;
pub mod proof;
pub mod serialize;
pub mod varint;
pub mod verify;
