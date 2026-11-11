// Property 2: client IP resolution.
// proves S6.3
use axum::http::{HeaderMap, HeaderValue};
use kyrbeis_api::sandbox::client_ip;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<Ipv4Addr>().prop_map(|a| a.to_string()),
        any::<std::net::Ipv6Addr>().prop_map(|a| a.to_string()),
        "[ -~]{0,40}",
        any::<String>(),
    ]
}

fn socket() -> impl Strategy<Value = Option<SocketAddr>> {
    prop_oneof![
        Just(None),
        (any::<IpAddr>(), any::<u16>()).prop_map(|(i, p)| Some(SocketAddr::new(i, p))),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/sandbox_ip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn header_then_socket_then_unspecified(
        t in text(),
        sock in socket(),
        xff in any::<Ipv4Addr>(),
        with_header in any::<bool>(),
    ) {
        let mut h = HeaderMap::new();
        h.insert("x-forwarded-for", HeaderValue::from_str(&xff.to_string()).unwrap());
        let mut header_ip = None;
        if with_header
            && let Ok(v) = HeaderValue::from_str(&t)
        {
            h.insert("true-client-ip", v);
            header_ip = t.parse::<IpAddr>().ok();
        }
        let expected = header_ip
            .or(sock.map(|s| s.ip()))
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        prop_assert_eq!(client_ip(&h, sock), expected);
    }
}

#[test]
fn forwarded_for_alone_is_ignored() {
    let mut h = HeaderMap::new();
    h.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.9"));
    assert_eq!(client_ip(&h, None), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
}
