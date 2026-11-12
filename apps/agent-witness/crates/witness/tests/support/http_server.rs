//! A fake Kyrbeis HTTP server for adapter tests. Records every request and
//! replies from a script keyed by method and path.
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{Value, json};

/// One request as the server saw it.
#[derive(Debug, Clone)]
pub struct Recorded {
    pub method: String,
    pub path: String,
    pub authorization: Option<String>,
    pub body: Option<Value>,
}

/// A scripted reply.
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

impl Reply {
    pub fn new(status: u16, body: Value) -> Self {
        Reply { status, body }
    }
    pub fn not_found() -> Self {
        Reply::new(
            404,
            json!({"error": "unknown_document", "message": "no such document"}),
        )
    }
    pub fn error(status: u16, code: &str) -> Self {
        Reply::new(status, json!({"error": code, "message": "scripted"}))
    }
    pub fn document(version: u64, data: Value) -> Self {
        Reply::new(
            200,
            json!({"version": version, "canonical": {"data": data}}),
        )
    }
}

type Script = HashMap<String, Reply>;

pub struct FakeServer {
    pub base_url: String,
    log: Arc<Mutex<Vec<Recorded>>>,
}

impl FakeServer {
    /// Start on 127.0.0.1:0. Unscripted GETs answer 404 `unknown_document`;
    /// unscripted writes answer 500 `unscripted`.
    pub fn start(script: Vec<(&str, &str, Reply)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base_url = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Vec::new()));
        let script: Script = script
            .into_iter()
            .map(|(m, p, r)| (format!("{m} {p}"), r))
            .collect();
        let (log2, script) = (log.clone(), Arc::new(script));
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (log, script) = (log2.clone(), script.clone());
                thread::spawn(move || serve(stream, &log, &script));
            }
        });
        FakeServer { base_url, log }
    }

    /// A base URL nobody listens on.
    pub fn dead_url() -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", l.local_addr().unwrap())
    }

    pub fn requests(&self) -> Vec<Recorded> {
        self.log.lock().unwrap().clone()
    }

    pub fn posts(&self) -> Vec<Recorded> {
        self.requests()
            .into_iter()
            .filter(|r| r.method == "POST")
            .collect()
    }

    /// The `writes` array of every block POST, flattened in order.
    pub fn block_writes(&self) -> Vec<Value> {
        let blocks = self
            .posts()
            .into_iter()
            .filter(|r| r.path.ends_with("/blocks"));
        blocks
            .flat_map(|r| r.body.unwrap()["writes"].as_array().unwrap().clone())
            .collect()
    }
}

fn serve(mut stream: TcpStream, log: &Mutex<Vec<Recorded>>, script: &Script) {
    let Some(rec) = read_request(&mut stream) else {
        return;
    };
    let reply = script
        .get(&format!("{} {}", rec.method, rec.path))
        .cloned()
        .unwrap_or_else(|| {
            if rec.method == "GET" {
                Reply::not_found()
            } else {
                Reply::error(500, "unscripted")
            }
        });
    log.lock().unwrap().push(rec);
    let body = reply.body.to_string();
    let head = format!(
        "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.status,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn read_request(stream: &mut TcpStream) -> Option<Recorded> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..end]).to_string();
    let mut lines = head.lines();
    let mut first = lines.next()?.split_whitespace();
    let (method, target) = (first.next()?.to_string(), first.next()?.to_string());
    let header = |name: &str| {
        lines.clone().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    let len: usize = header("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let authorization = header("authorization");
    while buf.len() < end + len {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let body = (len > 0)
        .then(|| serde_json::from_slice(&buf[end..]).ok())
        .flatten();
    let path = target.split('?').next()?.to_string();
    Some(Recorded {
        method,
        path,
        authorization,
        body,
    })
}
