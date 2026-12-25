//! A custom domain holding the box to its edge.

use super::support::{gw, official_edge, route};
use crate::{HeldByDomain, PathEnv, Reach};
use losos_edge_path::{EdgeStatus, PathRule, Tier};

#[test]
fn a_custom_domain_holds_the_box_to_its_edge() {
    let edges = vec![gw("office", "gw-a"), gw("office", "gw-b"), official_edge()];
    // The domain went live while the box used gw-b.
    let (on_b, _) = route(&edges, Some("office"), Some("http://gw-b.local:8443"), None);
    let held = PathEnv::path(&PathEnv::render(&on_b.unwrap(), None)).unwrap();
    assert_eq!(*held.url(), "http://gw-b.local:8443");
    assert_eq!(*held.tunnel(), "gw-b.local:2333");
    assert_eq!(held.tier(), Tier::Secondary);
    assert_eq!(held.cluster().as_deref(), Some("office"));
    // While gw-b answers: gw-b, even with gw-a first by name.
    let (path, cluster) = route(&edges, Some("office"), None, Some(&held));
    assert_eq!(path.unwrap().member().as_deref(), Some("gw-b"));
    assert_eq!(cluster.as_deref(), Some("office"));
    // gw-b is gone: no failover to gw-a, no tertiary; it keeps dialling gw-b.
    let without_b = vec![gw("office", "gw-a"), official_edge()];
    let (path, _) = route(
        &without_b,
        Some("office"),
        Some("http://gw-b.local:8443"),
        Some(&held),
    );
    assert_eq!(*path.unwrap().url(), "http://gw-b.local:8443");
    // Held to the official edge (a tertiary path): a gateway coming up
    // on the LAN does not pull the box off it.
    let tertiary = PathEnv::path(
        "LOSOS_EDGE_PATH_URL=https://edge.losos.cfd\n\
         LOSOS_EDGE_PATH_TUNNEL=edge.losos.cfd:2333\n\
         LOSOS_EDGE_PATH_SOURCE=configured\n",
    )
    .unwrap();
    assert_eq!(tertiary.tier(), Tier::Tertiary);
    let (path, _) = route(&edges, None, None, Some(&tertiary));
    assert_eq!(path.unwrap().tier(), Tier::Tertiary);
    let mut status = EdgeStatus::found(edges, true, None);
    status.route(
        &PathRule::default()
            .with_member_of(Some("office"))
            .with_hold(Some(&held)),
    );
    assert_eq!(status.held().as_deref(), Some("http://gw-b.local:8443"));
    assert!(Reach::join(&status, "office")
        .unwrap_err()
        .downcast_ref::<HeldByDomain>()
        .is_some());
    assert_eq!(status.to_json()["held"], "http://gw-b.local:8443");
    assert_eq!(PathEnv::path("LOSOS_EDGE_PATH_URL=x\n"), None);
}
