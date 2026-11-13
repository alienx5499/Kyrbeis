//! Core invoice rules: no IO, no async.
pub mod fy;
pub mod gstin;
pub mod number;

pub mod change;
pub mod credit_note;
pub mod error;
pub mod ids;
pub mod index;
pub mod invoice;
pub mod json;
pub mod money;
pub mod tax;
