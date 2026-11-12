//! The path of an agent action: a repo-relative path, or redacted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathField {
    Repo(String),
    Redacted,
}
