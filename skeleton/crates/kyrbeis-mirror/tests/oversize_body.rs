//! Pins the bounded reader of the git mirror when the answer has no
//! `Content-Length` (structure-cleanup S13.1).

use std::time::Duration;

use crate::common::entry;
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::AppError;
use kyrbeis_mirror::git::GitMirror;
use kyrbeis_mirror::git_config::GitConfig;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// A loopback server that answers every request with `body` and no
/// `Content-Length`; the body ends when the connection closes.
async fn serve_without_length(body: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let body = body.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match sock.read(&mut tmp).await {
                        Ok(n) if n > 0 => buf.extend_from_slice(&tmp[..n]),
                        _ => return,
                    }
                }
                let _ = sock
                    .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")
                    .await;
                let _ = sock.write_all(&body).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    url
}

#[tokio::test]
async fn oversize_body_without_length_rejected() {
    let url = serve_without_length(vec![b'x'; 5000]).await;
    let cfg = GitConfig::new("o/r".into(), "fake-token-not-real".into(), url).unwrap();
    let mirror = GitMirror::new(cfg, Duration::from_secs(2), 100).unwrap();
    let e = mirror.publish(&entry("led", 1, 1, None)).await.unwrap_err();
    assert!(matches!(&e, AppError::Store(t) if t == "mirror response too large"));
}
