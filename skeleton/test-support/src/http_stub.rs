//! A loopback HTTP stub server for HTTP client tests. No external network.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// What the stub answers. With an `etag`, a request whose `If-None-Match`
/// names that tag gets `304` and no body, as GitHub answers.
pub struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
    pub delay_ms: u64,
    pub etag: Option<String>,
}

impl Reply {
    pub fn ok(body: Vec<u8>) -> Self {
        Self {
            status: 200,
            body,
            delay_ms: 0,
            etag: None,
        }
    }
    pub fn status(status: u16) -> Self {
        Self {
            status,
            body: b"no".to_vec(),
            delay_ms: 0,
            etag: None,
        }
    }
    pub fn with_etag(self, tag: &str) -> Self {
        Self {
            etag: Some(tag.to_string()),
            ..self
        }
    }
}

/// A running stub: its base URL, the `METHOD path` lines, raw request heads and bodies.
pub struct Stub {
    pub url: String,
    pub hits: Arc<Mutex<Vec<String>>>,
    pub heads: Arc<Mutex<Vec<String>>>,
    pub bodies: Arc<Mutex<Vec<Vec<u8>>>>,
}

type Handler = dyn Fn(&str, &str, &[u8]) -> Reply + Send + Sync;

pub async fn start(handler: impl Fn(&str, &str, &[u8]) -> Reply + Send + Sync + 'static) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("addr"));
    let hits = Arc::new(Mutex::new(Vec::new()));
    let heads = Arc::new(Mutex::new(Vec::new()));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let handler: Arc<Handler> = Arc::new(handler);
    let seen = (hits.clone(), heads.clone(), bodies.clone());
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let (handler, seen) = (handler.clone(), seen.clone());
            tokio::spawn(async move {
                let Some((method, path, body, head)) = read_request(&mut sock).await else {
                    return;
                };
                seen.0
                    .lock()
                    .expect("lock")
                    .push(format!("{method} {path}"));
                seen.1.lock().expect("lock").push(head.clone());
                seen.2.lock().expect("lock").push(body.clone());
                let mut reply = handler(&method, &path, &body);
                tokio::time::sleep(Duration::from_millis(reply.delay_ms)).await;
                let mut extra = String::new();
                if let Some(tag) = &reply.etag {
                    let asked = format!("if-none-match: {}", tag.to_ascii_lowercase());
                    if head.to_ascii_lowercase().lines().any(|l| l.trim() == asked) {
                        reply.status = 304;
                        reply.body.clear();
                    }
                    extra = format!("ETag: {tag}\r\n");
                }
                let head = format!(
                    "HTTP/1.1 {} X\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
                    reply.status,
                    reply.body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(&reply.body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    Stub {
        url,
        hits,
        heads,
        bodies,
    }
}

/// A base URL where nothing listens.
pub async fn dead_url() -> String {
    let l = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    format!("http://{}", l.local_addr().expect("addr"))
}

async fn read_request(
    sock: &mut tokio::net::TcpStream,
) -> Option<(String, String, Vec<u8>, String)> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    let split = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let n = sock.read(&mut tmp).await.ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..split]).to_string();
    let mut first = head.lines().next()?.split_whitespace();
    let (method, path) = (first.next()?.to_owned(), first.next()?.to_owned());
    let len = head
        .lines()
        .find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().parse().ok())
        })
        .flatten()
        .unwrap_or(0usize);
    while buf.len() < split + len {
        let n = sock.read(&mut tmp).await.ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
    }
    Some((method, path, buf[split..].to_vec(), head))
}
