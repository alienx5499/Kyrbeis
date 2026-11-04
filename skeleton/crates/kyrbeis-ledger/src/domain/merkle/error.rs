// MerkleError: the four reasons a tree, proof or frontier call is refused.
// `Display` is written by hand, one fixed text per variant; `Error` is empty
// because there is no source error.
use std::fmt;

/// Why a tree, proof or frontier call was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MerkleError {
    IndexOutOfRange,
    SizeOutOfRange,
    InvalidRange,
    InvalidFrontier,
}

impl fmt::Display for MerkleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            MerkleError::IndexOutOfRange => "leaf index is not below the tree size",
            MerkleError::SizeOutOfRange => {
                "size is out of range: more than the leaves held, or past the largest tree size"
            }
            MerkleError::InvalidRange => {
                "old size must be at least 1 and no more than the new size"
            }
            MerkleError::InvalidFrontier => {
                "frontier edge length does not match the number of set bits in the size"
            }
        };
        f.write_str(text)
    }
}

impl std::error::Error for MerkleError {}
