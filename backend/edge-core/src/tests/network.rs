//! Which addresses are on the box's own network.

use super::sample::Sample;
use super::support::{ip, lan_edge};
use losos_edge_path::{on_own_network, parse_if_inet6, parse_proc_route, EdgeStatus, Net, Source};
use std::net::IpAddr;
use std::vec::Vec;

#[test]
fn the_boxs_own_networks_come_from_proc() {
    let v4 = parse_proc_route(Sample::Route.as_str());
    assert_eq!(v4.len(), 1, "{v4:?}");
    assert!(v4[0].contains(ip("192.168.1.2")));
    assert!(!v4[0].contains(ip("192.168.2.2")));
    let v6 = parse_if_inet6(Sample::Inet6.as_str());
    assert_eq!(v6.len(), 2, "{v6:?}");
    assert!(v6.iter().any(|n| n.contains(ip("fd00::1"))));
    assert!(v6.iter().any(|n| n.contains(ip("fe80::1"))));
}

#[test]
fn only_private_addresses_on_the_boxs_links_count_as_its_network() {
    let nets = parse_proc_route(Sample::Route.as_str());
    assert!(on_own_network(&[ip("192.168.1.2")], &nets));
    // Another private network, routed to: not this box's link.
    assert!(!on_own_network(&[ip("192.168.2.2")], &nets));
    // A public address on a link is still somebody else's network.
    let public = vec![Net {
        addr: ip("203.0.113.0"),
        len: 24,
    }];
    assert!(!on_own_network(&[ip("203.0.113.5")], &public));
    // A global IPv6 prefix on the box's link is that link.
    let v6 = vec![Net {
        addr: ip("2001:db8:1::"),
        len: 64,
    }];
    assert!(on_own_network(&[ip("2001:db8:1::2")], &v6));
    assert!(!on_own_network(&[ip("2001:db8:2::2")], &v6));
    // Nothing resolved, or one address elsewhere, is not the network.
    assert!(!on_own_network(&[], &nets));
    assert!(!on_own_network(&[ip("192.168.1.2"), ip("10.0.0.2")], &nets));
}

#[test]
fn an_edge_counts_as_on_the_network_when_registrar_and_tunnel_resolve_there() {
    let nets = parse_proc_route(Sample::Route.as_str());
    let resolve = |h: &str| -> Vec<IpAddr> {
        match h {
            "office.local" | "192.168.1.2" => vec![ip("192.168.1.2")],
            "far.local" => vec![ip("192.168.2.2")],
            _ => vec![],
        }
    };
    let mut far_tunnel = lan_edge("http://office.local:8443", false);
    far_tunnel.tunnel = Some("far.local:2333".into());
    let mut configured = lan_edge("http://office.local:8443", false);
    configured.source = Source::Configured;
    let mut status = EdgeStatus::found(
        vec![
            lan_edge("http://office.local:8443", false),
            lan_edge("http://far.local:8443", false),
            far_tunnel,
            configured,
        ],
        true,
        None,
    );
    status.mark_on_network(&nets, resolve);
    let marks: Vec<bool> = status.edges.iter().map(|e| e.on_network).collect();
    assert_eq!(marks, [true, false, false, false]);
}
