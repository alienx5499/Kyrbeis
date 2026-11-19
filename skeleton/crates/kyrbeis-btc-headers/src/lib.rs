//! Bitcoin block headers from two independent public Esplora sources.
//!
//! The pure part (`error`, `hexutil`, `header`, `pow`, `accept`, `agree`)
//! has no IO and no async. The adapter part (`source`, `dual`, `cache`,
//! `esplora`) talks to the sources; `esplora` needs the `http` feature.
//!
//! # What this crate does not do
//!
//! Kyrbeis detects tampering; it does not prevent it. A rewritten history
//! can be changed without being detected only if nobody compares it with a
//! confirmed anchor, and these headers are what that comparison uses.
//!
//! When the two sources agree, that shows two websites served the same
//! header, and that the header has valid proof-of-work for its own stated
//! target. There is no check of the header chain: the crate does not
//! follow previous-block links to a known genesis or compare cumulative
//! work. Disagreement is reported, never resolved by picking one source.

pub mod accept;
pub mod agree;
pub mod cache;
pub mod dual;
pub mod error;
#[cfg(feature = "http")]
pub mod esplora;
pub mod header;
pub mod hexutil;
pub mod pow;
pub mod source;
