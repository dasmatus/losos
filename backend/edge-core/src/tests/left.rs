//! Leaving a gateway, and coming back to it.

use super::support::lan_edge;
use crate::Left;
use losos_edge_path::{Bans, Edge, EdgeStatus};

/// A gateway of `cluster`.
fn member(url: &str, cluster: &str) -> Edge {
    let mut edge = lan_edge(url, false);
    edge.set_cluster(Some(cluster.into()));
    edge
}

fn network() -> EdgeStatus {
    let edges = vec![
        member("http://a.local:8443", "office"),
        member("http://b.local:8443", "office"),
        member("http://z.local:8443", "lab"),
    ];
    EdgeStatus::found(edges, true, None)
}

#[test]
fn leaving_a_gateway_leaves_its_whole_cluster() {
    let mut left = Left::default();
    left.leave("http://a.local:8443/", &network());
    assert!(left.holds("http://a.local:8443"));
    assert!(left.holds("http://b.local:8443"));
    assert!(!left.holds("http://z.local:8443"));
    let bans = left.banning(Bans::default());
    assert!(bans.banned("http://b.local:8443", None));
    assert!(!bans.banned("http://z.local:8443", None));
}

#[test]
fn connecting_again_brings_it_back() {
    let mut left = Left::default();
    left.leave("http://a.local:8443", &network());
    let mut again = left.clone();
    left.rejoin("http://b.local:8443", &network());
    assert!(left.is_empty());
    again.rejoin_cluster("lab", &network());
    assert!(again.holds("http://a.local:8443"));
    again.rejoin_cluster("office", &network());
    assert!(again.is_empty());
}

#[test]
fn a_gateway_out_of_reach_is_left_alone() {
    let mut left = Left::default();
    left.leave("http://gone.local:8443", &EdgeStatus::unknown());
    assert_eq!(left.render(), "http://gone.local:8443\n");
}

#[test]
fn the_file_reads_back_and_drops_what_is_no_url() {
    let mut left = Left::default();
    assert_eq!(left.render(), "");
    left.leave("http://a.local:8443", &network());
    assert_eq!(Left::parse(&left.render()), left);
    assert!(Left::parse("not a url\n\n").is_empty());
}
