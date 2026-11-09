//! The Api_Client: the only way the tools reach the ledger (API-1.3). It
//! surfaces an Error_Body as its `error` code and message and nothing else.
use crate::config::{Config, Token};
use reqwest::{Client, RequestBuilder, Url};
use serde_json::Value;
use std::fmt;
use std::time::Duration;

const MAX_FIELD: usize = 200;

/// A tool error: the API's fixed error code and message only (MCP-1.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolError {
    pub code: String,
    pub message: String,
}

impl ToolError {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
        }
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    base: Url,
    token: Option<Token>,
}

impl fmt::Debug for ApiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiClient")
            .field("base", &self.base.as_str())
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

impl ApiClient {
    pub fn new(cfg: &Config) -> Result<Self, ToolError> {
        let base = Url::parse(&cfg.api_url)
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https") && !u.cannot_be_a_base())
            .ok_or_else(|| ToolError::new("bad_config", "KYRBEIS_API_URL is not an http(s) URL"))?;
        let http = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| ToolError::new("bad_config", "the HTTP client could not be built"))?;
        Ok(Self {
            http,
            base,
            token: cfg.token.clone(),
        })
    }

    pub fn has_token(&self) -> bool {
        self.token.is_some()
    }

    fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.base.clone();
        if let Ok(mut path) = url.path_segments_mut() {
            path.pop_if_empty().extend(segments);
        }
        url
    }

    /// `GET` on `segments` with optional query pairs.
    pub async fn get(
        &self,
        segments: &[&str],
        query: &[(&str, String)],
    ) -> Result<Value, ToolError> {
        send(self.http.get(self.url(segments)).query(query)).await
    }

    /// `POST` of a JSON body with the bearer token. The caller checks `has_token`
    /// first so that nothing is sent without one.
    pub async fn post(&self, segments: &[&str], body: &Value) -> Result<Value, ToolError> {
        let mut req = self.http.post(self.url(segments)).json(body);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token.expose());
        }
        send(req).await
    }
}

async fn send(req: RequestBuilder) -> Result<Value, ToolError> {
    let resp = req
        .send()
        .await
        .map_err(|_| ToolError::new("unreachable", "the API could not be reached"))?;
    let ok = resp.status().is_success();
    let bytes = resp
        .bytes()
        .await
        .map_err(|_| ToolError::new("bad_response", "the API response could not be read"))?;
    let value: Option<Value> = serde_json::from_slice(&bytes).ok();
    if ok {
        return value.ok_or_else(|| {
            ToolError::new("bad_response", "the API returned an unexpected response")
        });
    }
    Err(error_body(value.as_ref()))
}

fn error_body(value: Option<&Value>) -> ToolError {
    let field = |k: &str| {
        value?
            .get(k)?
            .as_str()
            .map(|s| s.chars().take(MAX_FIELD).collect::<String>())
    };
    match (field("error"), field("message")) {
        (Some(code), Some(message)) => ToolError { code, message },
        _ => ToolError::new("bad_response", "the API returned an unexpected response"),
    }
}
