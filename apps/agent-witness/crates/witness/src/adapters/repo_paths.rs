//! `PathCheck` over a repo root: the Redaction_Rule applied to journal paths (T2).

use std::path::PathBuf;

use crate::adapters::redact_path::redact_path;
use crate::app::port::PathCheck;
use crate::domain::PathField;

pub struct RepoPaths {
    root: PathBuf,
}

impl RepoPaths {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl PathCheck for RepoPaths {
    fn check(&self, raw: &str) -> PathField {
        redact_path(raw, &self.root)
    }
}
