use std::fmt;

/// Errors that can occur during canonical preimage serialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HashError {
    /// A floating-point number was found in the data field.
    FloatNotAllowed,
    /// An integer with absolute value >= 2^53 was found.
    IntegerOutOfRange,
    /// The document_id is not a valid lowercase UUID.
    InvalidDocumentId,
    /// A Delete operation has non-null data.
    DataOnDelete,
    /// A Put operation has null data.
    MissingDataOnPut,
    /// Two keys became identical after NFC normalization.
    DuplicateKeyAfterNormalization,
}

impl fmt::Display for HashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HashError::FloatNotAllowed => write!(f, "floating-point numbers are not allowed"),
            HashError::IntegerOutOfRange => write!(f, "integer out of safe range (|n| >= 2^53)"),
            HashError::InvalidDocumentId => write!(f, "document_id must be a lowercase UUID"),
            HashError::DataOnDelete => write!(f, "delete operation cannot have data"),
            HashError::MissingDataOnPut => write!(f, "put operation must have data"),
            HashError::DuplicateKeyAfterNormalization => {
                write!(f, "duplicate keys after NFC normalization")
            }
        }
    }
}

impl std::error::Error for HashError {}
