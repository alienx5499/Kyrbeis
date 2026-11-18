//! The ledger document layout of invoices and indexes (S7). The codec itself lives in
//! `app::document` so the application services can reach it without importing adapters.
pub use crate::app::document::{DocError, from_value, index_document, index_from_value, to_value};
