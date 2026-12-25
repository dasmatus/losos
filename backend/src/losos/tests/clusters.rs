use super::*;

#[test]
fn only_a_lan_edge_in_use_can_be_let_manage_the_box() {
    // The fake's edge passed the edge gateway checks, and a checked edge gateway
    // manages the boxes its owner lets it like any other LAN edge.
    let mut fake = FakeLosos::new();
    cmd_edge_manage(&mut fake, true).unwrap();
    assert_eq!(
        fake.state().managed_by().as_deref(),
        Some("http://edge.local:8443")
    );
    cmd_edge_manage(&mut fake, false).unwrap();
    assert_eq!(*fake.state().managed_by(), None);

    let mut fake = fake.with_company_edge();
    let doc = cmd_edge_manage(&mut fake, true).unwrap();
    assert_eq!(
        fake.state().managed_by().as_deref(),
        Some("http://edge.local:8443")
    );
    assert_eq!(doc["manage"]["active"], true);
    let doc = cmd_edge(&mut fake).unwrap();
    assert_eq!(doc["manage"]["managedBy"], "http://edge.local:8443");
    assert_eq!(doc["manage"]["candidate"]["url"], "http://edge.local:8443");

    // Switching off works with or without an edge.
    let mut gone = fake.without_edge();
    assert_eq!(cmd_edge(&mut gone).unwrap()["manage"]["active"], false);
    cmd_edge_manage(&mut gone, false).unwrap();
    assert_eq!(*gone.state().managed_by(), None);
    assert_eq!(
        cmd_edge_manage(&mut gone, true)
            .unwrap_err()
            .downcast_ref::<crate::edge::NotManageable>(),
        Some(&crate::edge::NotManageable::NoLocalEdge)
    );
}

#[test]
fn the_owner_moves_the_box_between_secondary_clusters() {
    use crate::edge::{Edge, EdgeStatus, Source, Tier};
    let gw = |cluster: &str, member: &str| {
        Edge::build()
            .name(member.into())
            .url(format!("http://{member}.local:8443"))
            .source(Source::Lan)
            .official(false)
            .gateway(None)
            .tunnel(Some(format!("{member}.local:2333")))
            .on_network(true)
            .tier(Tier::Secondary)
            .cluster(Some(cluster.into()))
            .member(Some(member.into()))
            .official_cluster(None)
            .latency_ms(None)
            .version(None)
            .done()
    };
    let mut fake = FakeLosos::new();
    fake.set_edge(EdgeStatus::found(
        vec![
            gw("office", "gw-a"),
            gw("office", "gw-b"),
            gw("lab", "gw-z"),
        ],
        true,
        None,
    ));
    let doc = cmd_edge(&mut fake).unwrap();
    assert_eq!(doc["cluster"], "office");
    assert_eq!(doc["path"]["tier"], "secondary");
    assert_eq!(doc["path"]["member"], "gw-a");
    assert_eq!(doc["clusters"][1]["gateways"][1], "gw-b");

    let doc = cmd_edge_cluster(&mut fake, Some("lab")).unwrap();
    assert_eq!(doc["cluster"], "lab");
    assert_eq!(doc["path"]["member"], "gw-z");
    let e = cmd_edge_cluster(&mut fake, Some("garage")).unwrap_err();
    assert_eq!(
        e.downcast_ref::<crate::edge::ClusterNotInReach>(),
        Some(&crate::edge::ClusterNotInReach::new("garage".into()))
    );
    assert_eq!(fake.edge().cluster().as_deref(), Some("lab"));

    // A custom domain holds the box where it is: no move, no settling anew.
    fake.edge_mut()
        .set_held(Some("http://gw-z.local:8443".into()));
    for target in [Some("office"), None] {
        let e = cmd_edge_cluster(&mut fake, target).unwrap_err();
        assert!(
            e.downcast_ref::<crate::edge::HeldByDomain>().is_some(),
            "{e}"
        );
    }
    assert_eq!(
        cmd_edge(&mut fake).unwrap()["held"],
        "http://gw-z.local:8443"
    );
}
