//! A header source that answers from a script, and a clock fixed to one text.
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::{AppError, Clock};
use std::collections::BTreeMap;

/// Scripted answer per height; an unscripted height is `Ok(None)`.
#[derive(Default)]
pub struct ScriptedHeaders(BTreeMap<u64, Result<Option<BlockHeader>, AppError>>);

impl ScriptedHeaders {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn script(mut self, height: u64, answer: Result<Option<BlockHeader>, AppError>) -> Self {
        self.0.insert(height, answer);
        self
    }
}

impl BitcoinHeaders for ScriptedHeaders {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        self.0
            .get(&height)
            .cloned()
            .unwrap_or(Ok(None))
            .map_err(AnchoringError::from)
    }
}

pub struct FixedClock(pub String);

impl Clock for FixedClock {
    fn now(&self) -> String {
        self.0.clone()
    }
}
