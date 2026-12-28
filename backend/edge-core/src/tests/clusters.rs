//! The secondary cluster a box settles in, and failover inside it.

use super::support::{gw, official_edge, route};
use losos_edge_path::Tier;

#[test]
fn a_box_settles_in_the_biggest_cluster_and_stays_on_its_gateway() {
    let edges = vec![
        gw("lab", "gw-z"),
        gw("office", "gw-b"),
        gw("office", "gw-a"),
        official_edge(),
    ];
    // No cluster yet: the one with the most gateways, the first gateway.
    let (path, cluster) = route(&edges, None, None, None);
    let path = path.unwrap();
    assert_eq!(cluster.as_deref(), Some("office"));
    assert_eq!(path.member().as_deref(), Some("gw-a"));
    assert_eq!(path.tier(), Tier::Secondary);
    // On gw-b now: stays there while it answers.
    let (path, _) = route(&edges, Some("office"), Some("http://gw-b.local:8443"), None);
    assert_eq!(path.unwrap().member().as_deref(), Some("gw-b"));
    // The owner put it in lab: lab, even though office is bigger.
    let (path, cluster) = route(&edges, Some("lab"), Some("http://gw-b.local:8443"), None);
    assert_eq!(path.unwrap().member().as_deref(), Some("gw-z"));
    assert_eq!(cluster.as_deref(), Some("lab"));
    // A tie goes by name.
    let tie = vec![gw("b-site", "gw-1"), gw("a-site", "gw-2")];
    assert_eq!(route(&tie, None, None, None).1.as_deref(), Some("a-site"));
}

#[test]
fn a_failover_stays_in_the_cluster_and_then_goes_tertiary() {
    // gw-a went quiet: the box moves to gw-b of the same cluster.
    let edges = vec![gw("office", "gw-b"), gw("lab", "gw-z"), official_edge()];
    let (path, cluster) = route(&edges, Some("office"), Some("http://gw-a.local:8443"), None);
    let path = path.unwrap();
    assert_eq!(path.member().as_deref(), Some("gw-b"));
    assert_eq!(cluster.as_deref(), Some("office"));
    // No gateway of office answers: straight to the official edge, never
    // to lab's gateway, and the box is still in office.
    let edges = vec![gw("lab", "gw-z"), official_edge()];
    let (path, cluster) = route(&edges, Some("office"), Some("http://gw-b.local:8443"), None);
    let path = path.unwrap();
    assert_eq!(path.tier(), Tier::Tertiary);
    assert_eq!(*path.url(), "https://edge.losos.cfd");
    assert_eq!(*path.cluster(), None);
    assert_eq!(cluster.as_deref(), Some("office"));
    // Nothing at all.
    let (path, cluster) = route(&[gw("lab", "gw-z")], Some("office"), None, None);
    assert_eq!(path, None);
    assert_eq!(cluster.as_deref(), Some("office"));
    // Back in reach: back to secondary.
    let (path, _) = route(
        &[gw("office", "gw-a"), official_edge()],
        Some("office"),
        Some("https://edge.losos.cfd"),
        None,
    );
    assert_eq!(path.unwrap().tier(), Tier::Secondary);
}
