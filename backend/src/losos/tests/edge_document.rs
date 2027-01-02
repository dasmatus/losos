use super::*;

#[test]
fn the_edge_document_names_what_was_found_and_what_was_tried() {
    let mut fake = FakeLosos::new();
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["reachable"], true);
    assert_eq!(doc["edges"][0]["name"], "edge");
    assert_eq!(doc["edges"][0]["url"], "http://edge.local:8443");
    assert_eq!(doc["edges"][0]["source"], "lan");
    assert_eq!(doc["lanSearched"], true);

    let mut fake = FakeLosos::new().without_edge();
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["reachable"], false);
    assert_eq!(doc["edges"], serde_json::json!([]));
    assert_eq!(doc["discovery"]["state"], "none");
    assert_eq!(doc["discovery"]["lastLookedAt"], 1);
    let body = doc.to_string();
    assert!(
        !body.contains("dasmat") && !body.contains("register."),
        "GET /api/edge must not invent a host, got {body}"
    );
}

#[test]
fn the_edge_document_says_when_the_box_is_searching_for_a_gateway() {
    let mut fake = FakeLosos::new();
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["discovery"]["state"], "found");
    assert_eq!(doc["discovery"]["lastLookedAt"], 1);
    assert_eq!(doc["edges"][0]["url"], "http://edge.local:8443");

    let mut fake = FakeLosos::new().searching_for_edge();
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["discovery"]["state"], "searching");
    assert_eq!(doc["discovery"]["lastLookedAt"], Value::Null);
    assert_eq!(doc["reachable"], false);
    let body = doc.to_string();
    assert!(
        !body.contains("dasmat") && !body.contains("register."),
        "a searching document must not name a host, got {body}"
    );

    let mut fake = FakeLosos::new().without_edge();
    fake.set_quirk(crate::fake::Quirk::Edgeless, true);
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["edgeless"], true);
    assert_eq!(doc["discovery"]["state"], "none");
}

#[test]
fn the_edge_document_lists_every_discovered_gateway() {
    use crate::edge::{Edge, EdgeStatus, Source, Tier};
    let mut fake = FakeLosos::new();
    fake.set_edge(EdgeStatus::found(
        vec![
            Edge::build()
                .name("office".into())
                .url("http://office.local:8443".into())
                .source(Source::Lan)
                .official(false)
                .gateway(None)
                .tunnel(Some("office.local:2333".into()))
                .on_network(true)
                .tier(Tier::Secondary)
                .cluster(Some("office".into()))
                .member(Some("office".into()))
                .official_cluster(None)
                .latency_ms(Some(12))
                .version(Some("0.6.0".into()))
                .done(),
            Edge::build()
                .name("garage".into())
                .url("http://garage.local:8443".into())
                .source(Source::Lan)
                .official(false)
                .gateway(None)
                .tunnel(Some("garage.local:2333".into()))
                .on_network(true)
                .tier(Tier::Secondary)
                .cluster(Some("lab".into()))
                .member(Some("garage".into()))
                .official_cluster(None)
                .latency_ms(Some(40))
                .version(None)
                .done(),
        ],
        true,
        None,
    ));
    fake.edge_mut().set_checked_at(Some(1));
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["edges"].as_array().map(Vec::len), Some(2));
    assert_eq!(doc["edges"][0]["url"], "http://office.local:8443");
    assert_eq!(doc["edges"][1]["name"], "garage");
    assert_eq!(doc["edges"][0]["latencyMs"], 12);
    let body = doc.to_string();
    assert!(
        !body.contains("dasmat") && !body.contains("register."),
        "the list must not invent a host, got {body}"
    );

    EdgeLink::path(&mut fake, Some("http://garage.local:8443")).unwrap();
    assert_eq!(
        fake.preferred_url().as_deref(),
        Some("http://garage.local:8443")
    );
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["path"]["url"],
        "http://garage.local:8443"
    );
    EdgeLink::path(&mut fake, None).unwrap();
    assert_eq!(*fake.preferred_url(), None);
    assert!(EdgeLink::path(&mut fake, Some("http://gone.local:8443"))
        .unwrap_err()
        .downcast_ref::<crate::edge::PathNotInReach>()
        .is_some());
}
