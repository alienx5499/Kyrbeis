//! Esplora HTTPS source (feature `http`, HDR-4). Adapter part.
use std::time::Duration;

use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::{AppError, Hash};
use reqwest::{Client, Response, StatusCode};

use crate::accept::accept_header;
use crate::error::HeaderError;
use crate::hexutil;
use crate::source::HeaderSource;

/// Bases used by default.
pub const DEFAULT_BASES: [&str; 2] = ["https://mempool.space", "https://blockstream.info"];

/// One Esplora explorer with a request timeout and a response size limit.
#[derive(Debug, Clone)]
pub struct EsploraSource {
    http: Client,
    base: String,
    max_response: usize,
}

impl EsploraSource {
    /// Use the given base URL.
    pub fn new(base: String, timeout: Duration, max_response: usize) -> Result<Self, HeaderError> {
        let http = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|_| HeaderError::Transport)?;
        Ok(Self {
            http,
            base: base.trim_end_matches('/').to_owned(),
            max_response,
        })
    }

    /// Use the two public explorers over HTTPS.
    pub fn defaults(timeout: Duration, max_response: usize) -> Result<[Self; 2], HeaderError> {
        let [a, b] = DEFAULT_BASES;
        Ok([
            Self::new(a.to_owned(), timeout, max_response)?,
            Self::new(b.to_owned(), timeout, max_response)?,
        ])
    }

    /// GET a path. `None` on 404, an error on any other non-200 status.
    async fn get(&self, path: &str) -> Result<Option<String>, HeaderError> {
        let resp = self
            .http
            .get(format!("{}{path}", self.base))
            .send()
            .await
            .map_err(map_err)?;
        match resp.status() {
            StatusCode::NOT_FOUND => return Ok(None),
            StatusCode::OK => {}
            other => return Err(HeaderError::Status(other.as_u16())),
        }
        let bytes = self.read_bounded(resp).await?;
        let text = String::from_utf8(bytes).map_err(|_| HeaderError::BadText)?;
        Ok(Some(text.trim_end().to_owned()))
    }

    async fn read_bounded(&self, mut resp: Response) -> Result<Vec<u8>, HeaderError> {
        if resp
            .content_length()
            .is_some_and(|n| n > self.max_response as u64)
        {
            return Err(HeaderError::Oversize);
        }
        let mut out = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(map_err)? {
            if out.len() + chunk.len() > self.max_response {
                return Err(HeaderError::Oversize);
            }
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }

    async fn fetch(&self, h: u64) -> Result<Option<BlockHeader>, HeaderError> {
        let Some(hash_text) = self.get(&format!("/api/block-height/{h}")).await? else {
            return Ok(None);
        };
        let named: Hash = hexutil::decode(&hash_text)?
            .try_into()
            .map_err(|_| HeaderError::BadLength)?;
        let Some(header_text) = self.get(&format!("/api/block/{hash_text}/header")).await? else {
            return Err(HeaderError::Status(404));
        };
        let bytes = hexutil::decode(&header_text)?;
        accept_header(&bytes, &named).map(Some)
    }
}

impl HeaderSource for EsploraSource {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError> {
        self.fetch(h).await.map_err(AppError::from)
    }

    async fn try_header(&self, h: u64) -> Result<Option<BlockHeader>, HeaderError> {
        self.fetch(h).await
    }
}

/// Keep only the kind of failure; the reqwest text can hold the URL.
fn map_err(e: reqwest::Error) -> HeaderError {
    if e.is_timeout() {
        HeaderError::Timeout
    } else {
        HeaderError::Transport
    }
}
