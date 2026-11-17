//! The path of an agent action: a repo-relative path, or one of three
//! states that keep no path text. Requirements H12.1, H12.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathField {
    /// A path inside the repo, in clear.
    Repo(String),
    /// The tool call named no file.
    NoFile,
    /// The file is outside the repo; only the call hashes are kept.
    OutsideRepo,
    /// A secret file name or an unreadable path.
    Redacted,
}

impl PathField {
    /// The stored `path_state` text; `None` for a repo path.
    pub fn state(&self) -> Option<&'static str> {
        match self {
            PathField::Repo(_) => None,
            PathField::NoFile => Some("no_file"),
            PathField::OutsideRepo => Some("outside_repo"),
            PathField::Redacted => Some("redacted"),
        }
    }

    /// A non-repo state from its stored text.
    pub fn from_state(text: &str) -> Option<PathField> {
        match text {
            "no_file" => Some(PathField::NoFile),
            "outside_repo" => Some(PathField::OutsideRepo),
            "redacted" => Some(PathField::Redacted),
            _ => None,
        }
    }
}
