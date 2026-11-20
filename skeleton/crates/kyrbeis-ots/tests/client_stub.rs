//! Calendar client against a loopback stub (ANC-10.1 to 10.5, ANC-1.3).

use std::process::Command;
use std::time::Duration;

use crate::stub::{Reply, dead_url, start};
use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::client::CalendarClient;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, MAGIC, Node, Op, Proof, Receipt};
use kyrbeis_ots::serialize::serialize;
use kyrbeis_ots::verify::verify;
use sha2::{Digest, Sha256};

const ROOT: [u8; 32] = [7u8; 32];
const APPEND: [u8; 2] = [0xaa, 0xbb];

fn client(bases: Vec<String>, timeout_ms: u64, max: usize) -> CalendarClient {
    CalendarClient::new(bases, Duration::from_millis(timeout_ms), max).expect("client")
}

/// Serialize `tree` as a bare fragment: a proof without its header and digest.
fn fragment(start: [u8; 32], tree: Node) -> Vec<u8> {
    let full = serialize(&Proof {
        digest: start,
        tree,
    });
    full[MAGIC.len() + 2 + 32..].to_vec()
}

fn pending_fragment(url: &str) -> Vec<u8> {
    let leaf = Node::Attest(Attestation::Pending {
        url: url.to_owned(),
    });
    let tree = Node::Step {
        op: Op::Append(APPEND.to_vec()),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(leaf),
        }),
    };
    fragment(ROOT, tree)
}

fn commitment() -> [u8; 32] {
    Sha256::digest([ROOT.as_slice(), APPEND.as_slice()].concat()).into()
}

fn bitcoin_fragment() -> Vec<u8> {
    fragment(
        commitment(),
        Node::Attest(Attestation::Bitcoin { height: 100 }),
    )
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[tokio::test]
async fn submit_returns_verbatim_receipts_of_calendars_that_answered() {
    let good = start(|m, p, body| {
        assert_eq!((m, p), ("POST", "/digest"));
        assert_eq!(body, ROOT);
        Reply::ok(pending_fragment("http://cal"))
    })
    .await;
    let bad = start(|_, _, _| Reply::status(500)).await;
    let c = client(vec![bad.url.clone(), good.url.clone()], 2000, 4096);
    let receipts = c.submit(&ROOT).await.expect("submit");
    assert_eq!(
        receipts,
        vec![Receipt {
            calendar: good.url.clone(),
            bytes: pending_fragment("http://cal")
        }]
    );
}

#[tokio::test]
async fn submit_errors_when_no_calendar_answers() {
    let bad = start(|_, _, _| Reply::status(500)).await;
    let c = client(vec![bad.url.clone(), dead_url().await], 2000, 4096);
    assert_eq!(c.submit(&ROOT).await, Err(OtsError::Calendar));
}

#[tokio::test]
async fn submit_refuses_an_answer_that_is_not_a_fragment() {
    let s = start(|_, _, _| Reply::ok(vec![0x99, 0x01])).await;
    let c = client(vec![s.url.clone()], 2000, 4096);
    assert!(c.submit(&ROOT).await.is_err());
}

#[tokio::test]
async fn upgrade_returns_none_while_calendar_has_no_attestation() {
    let s = start(|_, _, _| Reply::status(404)).await;
    let c = client(vec![s.url.clone()], 2000, 4096);
    let r = Receipt {
        calendar: s.url.clone(),
        bytes: pending_fragment(&s.url),
    };
    assert_eq!(c.upgrade(&ROOT, &r).await, Ok(None));
    let want = format!("GET /timestamp/{}", hex(&commitment()));
    assert_eq!(*s.hits.lock().expect("lock"), vec![want]);
}

#[tokio::test]
async fn upgrade_returns_grafted_proof_bytes_without_claiming_confirmation() {
    let s = start(|_, _, _| Reply::ok(bitcoin_fragment())).await;
    let c = client(vec![s.url.clone()], 2000, 4096);
    let r = Receipt {
        calendar: s.url.clone(),
        bytes: pending_fragment(&s.url),
    };
    let bytes = c.upgrade(&ROOT, &r).await.expect("upgrade").expect("some");
    let proof = parse(&bytes).expect("detached proof");
    assert_eq!(proof.digest, ROOT);
    let reached = verify(&proof, &ROOT).expect("verify");
    assert_eq!(reached.len(), 1);
    assert_eq!(reached[0].attestation, Attestation::Bitcoin { height: 100 });
    assert_eq!(reached[0].message, commitment().to_vec());
}

#[tokio::test]
async fn upgrade_answer_with_only_pending_is_none() {
    let again = fragment(
        commitment(),
        Node::Attest(Attestation::Pending {
            url: "http://cal".into(),
        }),
    );
    let s = start(move |_, _, _| Reply::ok(again.clone())).await;
    let c = client(vec![s.url.clone()], 2000, 4096);
    let r = Receipt {
        calendar: s.url.clone(),
        bytes: pending_fragment(&s.url),
    };
    assert_eq!(c.upgrade(&ROOT, &r).await, Ok(None));
}

#[tokio::test]
async fn slow_calendar_times_out() {
    let s = start(|_, _, _| Reply {
        status: 200,
        body: pending_fragment("x"),
        delay_ms: 1500,
        etag: None,
    })
    .await;
    let c = client(vec![s.url.clone()], 200, 4096);
    assert_eq!(c.submit(&ROOT).await, Err(OtsError::Timeout));
    let r = Receipt {
        calendar: s.url.clone(),
        bytes: pending_fragment(&s.url),
    };
    assert_eq!(c.upgrade(&ROOT, &r).await, Err(OtsError::Timeout));
}

#[tokio::test]
async fn answer_above_size_limit_is_refused() {
    let s = start(|_, _, _| Reply::ok(vec![0u8; 5000])).await;
    let c = client(vec![s.url.clone()], 2000, 1000);
    assert_eq!(c.submit(&ROOT).await, Err(OtsError::Oversize));
    let r = Receipt {
        calendar: s.url.clone(),
        bytes: pending_fragment(&s.url),
    };
    assert_eq!(c.upgrade(&ROOT, &r).await, Err(OtsError::Oversize));
}

#[test]
fn defaults_point_at_the_two_pool_calendars_over_https() {
    use kyrbeis_ots::client::DEFAULT_CALENDARS;
    assert_eq!(DEFAULT_CALENDARS[0], "https://a.pool.opentimestamps.org");
    assert_eq!(DEFAULT_CALENDARS[1], "https://b.pool.opentimestamps.org");
    assert!(CalendarClient::with_defaults(Duration::from_secs(5), 1 << 16).is_ok());
}

// proves ANC-1.3
#[test]
fn dependency_tree_has_no_openssl() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "kyrbeis-ots",
            "--features",
            "http",
            "--target",
            "all",
            "-i",
            "openssl",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run cargo tree");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.trim().is_empty(), "openssl found in tree:\n{stdout}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && stderr.contains("did not match"),
        "unexpected: {stderr}"
    );
}

/// A receipt as the public pool issues it: the aggregator signs it, but the Pending attestation
/// names the calendar that keeps the commitment, and the commitment is 44 bytes, not 32.
fn pool_fragment(calendar: &str) -> Vec<u8> {
    let tree = Node::Step {
        op: Op::Append(APPEND.to_vec()),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(Node::Step {
                op: Op::Prepend(vec![1, 2, 3, 4]),
                next: Box::new(Node::Step {
                    op: Op::Append(vec![9; 8]),
                    next: Box::new(Node::Attest(Attestation::Pending {
                        url: calendar.to_owned(),
                    })),
                }),
            }),
        }),
    };
    fragment(ROOT, tree)
}

fn pool_commitment() -> Vec<u8> {
    [&[1, 2, 3, 4][..], commitment().as_slice(), &[9; 8]].concat()
}

#[tokio::test]
async fn upgrade_asks_the_calendar_named_in_the_receipt_not_the_aggregator() {
    let aggregator = start(|_, _, _| Reply::status(404)).await;
    let calendar = start(|_, _, _| {
        // a fragment's bytes do not depend on its starting message
        Reply::ok(fragment(
            [0u8; 32],
            Node::Attest(Attestation::Bitcoin { height: 100 }),
        ))
    })
    .await;
    let c = client(
        vec![aggregator.url.clone(), calendar.url.clone()],
        2000,
        4096,
    );
    let r = Receipt {
        calendar: aggregator.url.clone(),
        bytes: pool_fragment(&calendar.url),
    };
    let bytes = c.upgrade(&ROOT, &r).await.expect("upgrade").expect("some");
    let reached = verify(&parse(&bytes).expect("proof"), &ROOT).expect("verify");
    assert_eq!(reached[0].attestation, Attestation::Bitcoin { height: 100 });
    assert!(aggregator.hits.lock().expect("lock").is_empty());
    let want = format!("GET /timestamp/{}", hex(&pool_commitment()));
    assert_eq!(*calendar.hits.lock().expect("lock"), vec![want]);
}

#[tokio::test]
async fn upgrade_never_calls_a_calendar_it_does_not_know() {
    let aggregator = start(|_, _, _| Reply::status(404)).await;
    let c = client(vec![aggregator.url.clone()], 2000, 4096);
    let r = Receipt {
        calendar: aggregator.url.clone(),
        bytes: pool_fragment("http://169.254.169.254/latest"),
    };
    assert_eq!(c.upgrade(&ROOT, &r).await, Err(OtsError::Calendar));
    assert!(aggregator.hits.lock().expect("lock").is_empty());
}
