//! GitHub contents API calls (feature `http`, MIR-5). Adapter part.
//!
//! Every request carries the bearer token; error values keep only the kind of
//! failure, never a URL, body or header value (MIR-5.7).
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use reqwest::header::ETAG;
use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, Serialize};

use crate::error::MirrorError;
use crate::git_config::GitConfig;

const USER_AGENT: &str = "kyrbeis-mirror";
const ACCEPT: &str = "application/vnd.github+json";

/// A file as the contents API returns it.
#[derive(Clone)]
pub struct Remote {
    pub sha: String,
    pub bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct Contents {
    sha: String,
    content: String,
}

#[derive(Serialize)]
struct PutBody<'a> {
    message: &'a str,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha: Option<&'a str>,
}

/// Thin client over `GET` and `PUT` of repository contents. Keeps the last
/// copy and ETag of each file read, so a repeat read is a conditional `GET`.
pub struct Api {
    http: Client,
    cfg: GitConfig,
    max_response: usize,
    /// shortcut: one entry per file ever read, never evicted; fine for one
    /// mirror repo of small files, bound it if the repo grows large.
    kept: Mutex<HashMap<String, (String, Remote)>>,
}

impl Api {
    pub fn new(
        cfg: GitConfig,
        timeout: Duration,
        max_response: usize,
    ) -> Result<Self, MirrorError> {
        let http = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|_| MirrorError::Http)?;
        Ok(Self {
            http,
            cfg,
            max_response,
            kept: Mutex::new(HashMap::new()),
        })
    }

    fn url(&self, path: &str) -> String {
        let base = self.cfg.api_base().trim_end_matches('/');
        format!("{base}/repos/{}/contents/{path}", self.cfg.repo())
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.cfg.token().expose())
    }

    /// `None` on 404; any other non-200 status is `Http`. A file read before is
    /// asked for with `If-None-Match`; a `304` answers with the kept copy and,
    /// on GitHub, does not count against the rate limit.
    pub async fn get(&self, path: &str) -> Result<Option<Remote>, MirrorError> {
        let kept = self.kept_copy(path);
        let mut req = self
            .http
            .get(self.url(path))
            .header("Authorization", self.auth())
            .header("Accept", ACCEPT)
            .header("User-Agent", USER_AGENT);
        if let Some((tag, _)) = &kept {
            req = req.header("If-None-Match", tag);
        }
        let resp = req.send().await.map_err(map_err)?;
        match resp.status() {
            StatusCode::NOT_MODIFIED => return kept.map(|(_, r)| Some(r)).ok_or(MirrorError::Http),
            StatusCode::NOT_FOUND => {
                self.keep(path, None);
                return Ok(None);
            }
            StatusCode::OK => {}
            _ => return Err(MirrorError::Http),
        }
        let etag = resp
            .headers()
            .get(ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = self.read_bounded(resp).await?;
        let c: Contents = serde_json::from_slice(&body).map_err(|_| MirrorError::Http)?;
        let packed: String = c.content.chars().filter(|ch| !ch.is_whitespace()).collect();
        let bytes = STANDARD.decode(packed).map_err(|_| MirrorError::Http)?;
        let remote = Remote { sha: c.sha, bytes };
        self.keep(path, etag.map(|t| (t, remote.clone())));
        Ok(Some(remote))
    }

    /// The kept ETag and copy of `path`. A poisoned lock only skips the cache.
    fn kept_copy(&self, path: &str) -> Option<(String, Remote)> {
        self.kept.lock().ok()?.get(path).cloned()
    }

    /// Keeps (or with `None`, forgets) the copy of `path`.
    fn keep(&self, path: &str, copy: Option<(String, Remote)>) {
        if let Ok(mut kept) = self.kept.lock() {
            match copy {
                Some(c) => kept.insert(path.to_string(), c),
                None => kept.remove(path),
            };
        }
    }

    /// Create or update a file. 409, 422 and every other non-2xx status is `Http`.
    pub async fn put(
        &self,
        path: &str,
        message: &str,
        bytes: &[u8],
        sha: Option<&str>,
    ) -> Result<(), MirrorError> {
        let body = PutBody {
            message,
            content: STANDARD.encode(bytes),
            sha,
        };
        let body = serde_json::to_vec(&body).map_err(|_| MirrorError::Http)?;
        let resp = self
            .http
            .put(self.url(path))
            .header("Authorization", self.auth())
            .header("Accept", ACCEPT)
            .header("User-Agent", USER_AGENT)
            .header("Content-Type", "application/json")
            .body(body)
            .send()
            .await
            .map_err(map_err)?;
        if resp.status().is_success() {
            self.read_bounded(resp).await.map(|_| ())
        } else {
            Err(MirrorError::Http)
        }
    }

    async fn read_bounded(&self, mut resp: Response) -> Result<Vec<u8>, MirrorError> {
        if resp
            .content_length()
            .is_some_and(|n| n > self.max_response as u64)
        {
            return Err(MirrorError::Oversize);
        }
        let mut out = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(map_err)? {
            if out.len() + chunk.len() > self.max_response {
                return Err(MirrorError::Oversize);
            }
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

/// Keep only the kind of failure; the reqwest text can hold the URL.
fn map_err(e: reqwest::Error) -> MirrorError {
    if e.is_timeout() {
        MirrorError::Timeout
    } else {
        MirrorError::Http
    }
}

/// Percent-encodes one path segment.
pub fn segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
