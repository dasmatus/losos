//! What a resolve reply says about an edge.

use super::support::{browse, resolved};
use crate::Resolved;
use losos_edge_path::plain_http_url;
use serde_json::{json, Value};

#[test]
fn the_ipv4_address_wins_and_one_link_over_two_families_is_one_advert() {
    let adverts = browse();
    assert_eq!(adverts.len(), 1, "{adverts:?}");
    let a = &adverts[0];
    // resolved hands the name over as text; there is nothing to unescape.
    assert_eq!(*a.name(), "edge demo");
    assert_eq!(*a.host(), "edge.local");
    assert_eq!(*a.address(), "192.168.100.1");
    assert_eq!(a.port(), 8443);
    assert_eq!(a.url().as_deref(), Some("http://edge.local:8443"));
    assert_eq!(a.registrar_url(), "http://edge.local:8443");
    // Without IPv4, a routable IPv6 address before a link-local one.
    let v6 = resolved("edge.local.", 8443, &["fe80::1", "fd00::2"], &[]);
    let a = Resolved::advert("edge", &v6).unwrap();
    assert_eq!(*a.address(), "fd00::2");
    assert_eq!(*a.host(), "edge.local");
    let ll = resolved("edge.local", 8443, &["fe80::1"], &[]);
    assert_eq!(*Resolved::advert("edge", &ll).unwrap().address(), "fe80::1");
}

#[test]
fn an_edge_without_a_url_record_is_reached_by_address_and_port() {
    let reply = resolved("edge.local", 8443, &["10.0.0.2"], &[]);
    assert!(reply.get("txt").is_none());
    let a = Resolved::advert("edge", &reply).unwrap();
    assert_eq!(*a.url(), None);
    assert_eq!(a.registrar_url(), "http://10.0.0.2:8443");
    let reply6 = resolved("edge.local", 8443, &["fd00::2"], &[]);
    assert_eq!(
        Resolved::advert("edge", &reply6).unwrap().registrar_url(),
        "http://[fd00::2]:8443"
    );
}

#[test]
fn a_url_record_that_is_not_http_is_ignored() {
    let reply = resolved(
        "edge.local",
        8443,
        &["10.0.0.2"],
        &["url=javascript:alert(1)"],
    );
    assert_eq!(
        Resolved::advert("edge", &reply).unwrap().registrar_url(),
        "http://10.0.0.2:8443"
    );
    assert!(!plain_http_url("ftp://x"));
    assert!(!plain_http_url("http://"));
    assert!(!plain_http_url("http://a b"));
    assert!(plain_http_url("https://losos-edge.dasmat.us"));
    assert!(plain_http_url("http://[fd00::2]:8443/"));
}

#[test]
fn a_malformed_resolve_reply_is_no_advert() {
    let good = resolved("edge.local", 8443, &["10.0.0.2"], &["url=http://e:1"]);
    assert!(Resolved::advert("edge", &good).is_some());
    let without = |pointer: &str, key: &str| {
        let mut r = good.clone();
        r.pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .unwrap()
            .remove(key);
        r
    };
    let with = |pointer: &str, value: Value| {
        let mut r = good.clone();
        *r.pointer_mut(pointer).unwrap() = value;
        r
    };
    for (why, reply) in [
        ("no services", without("", "services")),
        ("no service", with("/services", json!([]))),
        ("services not a list", with("/services", json!({}))),
        ("no port", without("/services/0", "port")),
        ("port 0", with("/services/0/port", json!(0))),
        ("port past 65535", with("/services/0/port", json!(70000))),
        ("port as text", with("/services/0/port", json!("8443"))),
        ("no hostname", without("/services/0", "hostname")),
        ("empty hostname", with("/services/0/hostname", json!("."))),
        ("no addresses", without("/services/0", "addresses")),
        ("no address", with("/services/0/addresses", json!([]))),
        (
            "family and length disagree",
            with(
                "/services/0/addresses",
                json!([{"family": 10, "address": [10, 0, 0, 2]}]),
            ),
        ),
        (
            "a byte past 255",
            with(
                "/services/0/addresses",
                json!([{"family": 2, "address": [10, 0, 0, 256]}]),
            ),
        ),
        ("txt not a list", with("/txt", json!("url=http://e:1"))),
        ("not an object", json!("services")),
    ] {
        assert_eq!(Resolved::advert("edge", &reply), None, "{why}");
    }
    // One bad address beside a good one costs only itself.
    let mixed = with(
        "/services/0/addresses",
        json!([{"family": 2, "address": [1, 2]},
               {"family": 2, "address": [10, 0, 0, 3]}]),
    );
    assert_eq!(
        *Resolved::advert("edge", &mixed).unwrap().address(),
        "10.0.0.3"
    );
    // TXT keys are case-insensitive, and an entry that is not a string
    // is skipped.
    let txt = with("/txt", json!([7, "URL=http://e:2", "Tunnel=e:2333"]));
    let a = Resolved::advert("edge", &txt).unwrap();
    assert_eq!(a.url().as_deref(), Some("http://e:2"));
    assert_eq!(a.tunnel().as_deref(), Some("e:2333"));
}
