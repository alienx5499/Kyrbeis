//! Pins the bounded reader of the Esplora source when the answer has no
//! `Content-Length` (structure-cleanup S13.1).

use std::time::Duration;

use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_btc_headers::source::HeaderSource;
use kyrbeis_ledger::AppError;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const HEADER_HEX: &str = include_str!("fixtures/block-358391.hex");
const HASH: &str = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";

/// A loopback server whose answers carry no `Content-Length`. The height
/// answer is the right hash followed by blanks, so only the size limit can
/// stop it; every other path answers the real header within the limit.
async fn serve_without_length() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match sock.read(&mut tmp).await {
                        Ok(n) if n > 0 => buf.extend_from_slice(&tmp[..n]),
                        _ => return,
                    }
                }
                let head = String::from_utf8_lossy(&buf).to_string();
                let body = if head.contains("/api/block-height/") {
                    format!("{HASH}{}", " ".repeat(600))
                } else {
                    HEADER_HEX.trim().to_owned()
                };
                let _ = sock
                    .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")
                    .await;
                let _ = sock.write_all(body.as_bytes()).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    url
}

#[tokio::test]
async fn oversize_body_without_length_rejected() {
    let url = serve_without_length().await;
    let source = EsploraSource::new(url, Duration::from_secs(2), 400).expect("source");
    let got = source.header(358391).await;
    assert_eq!(got.unwrap_err(), AppError::HeaderUnavailable);
}
