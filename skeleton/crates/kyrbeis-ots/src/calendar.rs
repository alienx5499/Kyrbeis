//! The calendar port. The application uses calendars only through this trait (ANC-10.6).
use std::future::Future;

use crate::error::OtsError;
use crate::proof::Receipt;

/// Something that can timestamp a root and later upgrade the answer.
pub trait Calendar {
    /// Send `root` to the calendars; return the receipts of those that answered.
    ///
    /// Fails when no calendar answers.
    fn submit(
        &self,
        root: &[u8; 32],
    ) -> impl Future<Output = Result<Vec<Receipt>, OtsError>> + Send;

    /// Ask the receipt's calendar for a Bitcoin attestation.
    ///
    /// Returns `None` while the calendar has none. Otherwise returns the
    /// serialized detached proof. Those bytes are not confirmation: the caller
    /// must still verify them against a Bitcoin block header.
    fn upgrade(
        &self,
        root: &[u8; 32],
        receipt: &Receipt,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, OtsError>> + Send;
}
