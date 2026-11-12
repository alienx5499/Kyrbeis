//! Domain errors. They name the offending field and never echo the offered value.
use std::fmt;

/// A value failed validation. Holds the field name only, never the value.
#[derive(Clone, PartialEq, Eq)]
pub struct DomainError {
    field: &'static str,
}

impl DomainError {
    pub fn new(field: &'static str) -> Self {
        Self { field }
    }

    /// Name of the field that was rejected.
    pub fn field(&self) -> &str {
        self.field
    }

    /// The same error attributed to another field (a bare hash becomes `args_hash`).
    pub fn with_field(self, field: &'static str) -> Self {
        Self { field }
    }
}

impl fmt::Debug for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DomainError {{ field: {:?} }}", self.field)
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid value for field `{}`", self.field)
    }
}

impl std::error::Error for DomainError {}
