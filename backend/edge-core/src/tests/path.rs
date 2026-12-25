//! Which edge becomes the path, and its tunnel endpoint.

use super::support::{browse, gateway};
use losos_edge_path::{
    assemble, assemble_with, bracketed_host, candidates, plain_endpoint, Source,
};
use serde_json::Value;

#[test]
fn the_advert_carries_the_tunnel_endpoint_and_an_old_one_gets_the_default_port() {
    let c = candidates(&gateway("gw.local:2333"));
    assert_eq!(c[0].tunnel().as_deref(), Some("gw.local:2333"));
    let c = candidates(&browse());
    assert_eq!(c[0].tunnel().as_deref(), Some("edge.local:2333"));
    // A malformed record is ignored, not dialled.
    let c = candidates(&gateway("gw.local:2333;rm"));
    assert_eq!(c[0].tunnel().as_deref(), Some("gw.local:2333"));
    assert!(plain_endpoint("[fe80::1]:2333"));
    assert!(!plain_endpoint("gw.local"));
    assert!(!plain_endpoint("gw.local:0"));
    assert!(!plain_endpoint("gw local:2333"));
    assert_eq!(bracketed_host("http://[fe80::1]:8443"), "[fe80::1]");
    assert_eq!(bracketed_host("https://edge.example"), "edge.example");
}

#[test]
fn the_path_is_the_lan_edge_then_the_configured_one_then_none() {
    let both = assemble_with(
        Some(&gateway("gw.local:2333")),
        Some("https://losos-edge.example"),
        Some("edge.losos.cfd:2333"),
        |_| true,
        |_| None,
        |_| None,
        1,
    );
    let path = both.path().clone().expect("a path");
    assert_eq!(path.source(), Source::Lan);
    assert_eq!(*path.url(), "http://gw.local:8443");
    assert_eq!(*path.tunnel(), "gw.local:2333");
    assert_eq!(both.to_json()["path"]["tunnel"], "gw.local:2333");

    let official_only = assemble_with(
        Some(&gateway("gw.local:2333")),
        Some("https://losos-edge.example"),
        Some("edge.losos.cfd:2333"),
        |url| url.starts_with("https://"),
        |_| None,
        |_| None,
        1,
    );
    let path = official_only.path().as_ref().expect("a path");
    assert_eq!(path.source(), Source::Configured);
    assert_eq!(*path.tunnel(), "edge.losos.cfd:2333");

    // A configured edge the box has no tunnel endpoint for can be found
    // but is not a path.
    let no_endpoint = assemble(
        None,
        Some("https://losos-edge.example"),
        |_| true,
        |_| None,
        1,
    );
    assert!(no_endpoint.reachable());
    assert_eq!(*no_endpoint.path(), None);

    let none = assemble(Some(&browse()), None, |_| false, |_| None, 1);
    assert_eq!(*none.path(), None);
    assert_eq!(none.to_json()["path"], Value::Null);
}
