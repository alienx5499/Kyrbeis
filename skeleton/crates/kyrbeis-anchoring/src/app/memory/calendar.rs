//! In-memory `Calendar` that serves bytes given by the test.
use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::proof::Receipt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Answers `submit` with fixed receipts and `upgrade` with fixed bytes.
/// `fail_next` makes the next call of either kind fail once.
#[derive(Debug, Clone)]
pub struct MemoryCalendar {
    receipts: Vec<Receipt>,
    upgrade_bytes: Option<Vec<u8>>,
    fail: Arc<AtomicBool>,
}

impl MemoryCalendar {
    pub fn new(receipts: Vec<Receipt>, upgrade_bytes: Option<Vec<u8>>) -> Self {
        Self {
            receipts,
            upgrade_bytes,
            fail: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The next `submit` or `upgrade` returns `OtsError::Calendar`.
    pub fn fail_next(&self) {
        self.fail.store(true, Ordering::SeqCst);
    }

    fn check(&self) -> Result<(), OtsError> {
        if self.fail.swap(false, Ordering::SeqCst) {
            Err(OtsError::Calendar)
        } else {
            Ok(())
        }
    }
}

impl Calendar for MemoryCalendar {
    async fn submit(&self, _root: &[u8; 32]) -> Result<Vec<Receipt>, OtsError> {
        self.check()?;
        Ok(self.receipts.clone())
    }

    async fn upgrade(
        &self,
        _root: &[u8; 32],
        _receipt: &Receipt,
    ) -> Result<Option<Vec<u8>>, OtsError> {
        self.check()?;
        Ok(self.upgrade_bytes.clone())
    }
}
