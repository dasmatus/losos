use super::*;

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
    fake.state_mut().set_claimed(true);
    fake.set_edge(EdgeStatus::found(
        vec![
            gw("office", "gw-a"),
            gw("office", "gw-b"),
            gw("lab", "gw-z"),
        ],
        true,
        None,
    ));
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["cluster"], "office");
    assert_eq!(doc["path"]["tier"], "secondary");
    assert_eq!(doc["path"]["member"], "gw-a");
    assert_eq!(doc["clusters"][1]["gateways"][1], "gw-b");

    let doc = EdgeLink::cluster(&mut fake, Some("lab")).unwrap();
    assert_eq!(doc["cluster"], "lab");
    assert_eq!(doc["path"]["member"], "gw-z");
    // The gateway they moved it to manages it from here on.
    let lab = "http://gw-z.local:8443";
    assert_eq!(fake.state().managed_by().as_deref(), Some(lab));
    let e = EdgeLink::cluster(&mut fake, Some("garage")).unwrap_err();
    assert_eq!(
        e.downcast_ref::<crate::edge::ClusterNotInReach>(),
        Some(&crate::edge::ClusterNotInReach::new("garage".into()))
    );
    assert_eq!(fake.edge().cluster().as_deref(), Some("lab"));

    // A custom domain holds the box where it is: no move, no settling anew.
    fake.edge_mut()
        .set_held(Some("http://gw-z.local:8443".into()));
    for target in [Some("office"), None] {
        let e = EdgeLink::cluster(&mut fake, target).unwrap_err();
        assert!(
            e.downcast_ref::<crate::edge::HeldByDomain>().is_some(),
            "{e}"
        );
    }
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["held"],
        "http://gw-z.local:8443"
    );
}
