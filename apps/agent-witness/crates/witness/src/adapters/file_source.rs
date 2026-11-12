//! A `LineSource` over a file on disk (W5.1).
use std::fs;
use std::path::PathBuf;

use crate::app::port::{LineSource, RawLine, SourceError};

/// Reads the local journal. Lines come back without their newline; empty lines are skipped.
#[derive(Debug, Clone)]
pub struct FileSource {
    path: PathBuf,
}

impl FileSource {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        FileSource { path: path.into() }
    }
}

impl LineSource for FileSource {
    fn lines(&self) -> Result<Vec<RawLine>, SourceError> {
        let bytes = fs::read(&self.path).map_err(|_| SourceError)?;
        let text = String::from_utf8(bytes).map_err(|_| SourceError)?;
        Ok(text
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .filter(|l| !l.is_empty())
            .map(|l| RawLine(l.to_string()))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_empty_lines_and_newlines() {
        let dir = std::env::temp_dir().join(format!("witness-fs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("j.log");
        fs::write(&f, "one\n\ntwo\r\nthree").unwrap();
        let got = FileSource::new(&f).lines().unwrap();
        let got: Vec<_> = got.into_iter().map(|l| l.0).collect();
        assert_eq!(got, vec!["one", "two", "three"]);
        assert_eq!(
            FileSource::new(dir.join("missing")).lines(),
            Err(SourceError)
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
