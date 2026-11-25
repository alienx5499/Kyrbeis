// Property 3: the client address follows the trust setting.
// proves S6.3, H5.1, H5.2
use axum::http::{HeaderMap, HeaderValue};
use kyrbeis_api::sandbox::{client_ip, proxied_ip};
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
    fn header_only_when_trusted_then_socket_then_unspecified(
        t in text(),
        sock in socket(),
        xff in any::<Ipv4Addr>(),
        with_header in any::<bool>(),
        trusted in any::<bool>(),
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
        let header_ip = if trusted { header_ip } else { None };
        let expected = header_ip
            .or(sock.map(|s| s.ip()))
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
        prop_assert_eq!(client_ip(&h, sock, trusted), expected);
    }
}

#[test]
fn forwarded_for_alone_is_ignored() {
    let mut h = HeaderMap::new();
    h.insert("x-forwarded-for", HeaderValue::from_static("203.0.113.9"));
    for trusted in [false, true] {
        assert_eq!(
            client_ip(&h, None, trusted),
            IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        );
    }
}

#[test]
fn header_is_ignored_unless_trusted() {
    let mut h = HeaderMap::new();
    h.insert("true-client-ip", HeaderValue::from_static("203.0.113.9"));
    let sock = Some(SocketAddr::from(([198, 51, 100, 1], 4000)));
    assert_eq!(
        client_ip(&h, sock, false),
        IpAddr::V4(Ipv4Addr::new(198, 51, 100, 1))
    );
    assert_eq!(
        client_ip(&h, sock, true),
        IpAddr::V4(Ipv4Addr::new(203, 0, 113, 9))
    );
}

const KEY: &str = "proxy-key-0123456789abcdef-0123456";

fn proxied(key: Option<&str>, ip: Option<&str>) -> HeaderMap {
    let mut h = HeaderMap::new();
    if let Some(k) = key {
        h.insert("x-kyrbeis-proxy-key", HeaderValue::from_str(k).unwrap());
    }
    if let Some(ip) = ip {
        h.insert("x-kyrbeis-client-ip", HeaderValue::from_str(ip).unwrap());
    }
    h
}

#[test]
fn proxy_ip_is_used_with_the_configured_key() {
    let v4 = proxied(Some(KEY), Some("203.0.113.7"));
    assert_eq!(
        proxied_ip(&v4, Some(KEY)),
        Some(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7)))
    );
    let v6 = proxied(Some(KEY), Some("2001:db8::1"));
    assert_eq!(proxied_ip(&v6, Some(KEY)), "2001:db8::1".parse().ok());
}

#[test]
fn proxy_ip_is_ignored_without_a_matching_key() {
    let ip = Some("203.0.113.7");
    let other = "proxy-key-0123456789abcdef-0123457";
    for h in [
        proxied(Some(other), ip),
        proxied(Some("short"), ip),
        proxied(Some(""), ip),
        proxied(None, ip),
    ] {
        assert_eq!(proxied_ip(&h, Some(KEY)), None);
    }
    // No key configured: even the header pair that would match is ignored.
    assert_eq!(proxied_ip(&proxied(Some(KEY), ip), None), None);
}

#[test]
fn proxy_ip_that_is_not_an_address_is_ignored() {
    for bad in [
        "",
        "not-an-ip",
        "203.0.113.7, 198.51.100.1",
        "[2001:db8::1]",
        "203.0.113.7:80",
    ] {
        assert_eq!(
            proxied_ip(&proxied(Some(KEY), Some(bad)), Some(KEY)),
            None,
            "{bad:?}"
        );
    }
    assert_eq!(proxied_ip(&proxied(Some(KEY), None), Some(KEY)), None);
}
