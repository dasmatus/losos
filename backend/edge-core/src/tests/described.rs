//! What an edge says it is.

use super::support::gateway;
use losos_edge_path::{
    assemble_with, cluster_name, ClusterView, Described, EdgeStatus, Source, Tier,
};
use std::vec::Vec;

#[test]
fn an_edge_says_what_it_is() {
    let d = Described::parse_described(
        r#"{"role":"gateway","tier":"secondary","cluster":"office","member":"gw-a","gateways":[],"main":true}"#,
    )
    .unwrap();
    assert_eq!(
        d,
        Described::default()
            .with_gateway(true)
            .with_cluster(Some("office".into()))
            .with_member(Some("gw-a".into()))
    );
    let hub = Described::parse_described(r#"{"role":"hub","tier":"tertiary"}"#).unwrap();
    assert!(!hub.gateway());
    // A name that is not a DNS label is dropped, not written to the env
    // file.
    let odd = Described::parse_described(r#"{"role":"gateway","cluster":"a\nB=1"}"#).unwrap();
    assert_eq!(*odd.cluster(), None);
    assert_eq!(Described::parse_described("<html>"), None);
    assert_eq!(Described::parse_described("{}"), None);
    assert!(cluster_name("office"));
    assert!(cluster_name("gw.local"));
    assert!(cluster_name("[fe80::1]"));
    assert!(!cluster_name(""));
    assert!(!cluster_name("a b"));
    assert!(!cluster_name("a\nb"));
}

#[test]
fn the_configured_edge_is_tertiary_and_a_gateway_that_says_so_is_secondary() {
    let status = assemble_with(
        Some(&gateway("gw.local:2333")),
        Some("https://losos-edge.example"),
        Some("edge.losos.cfd:2333"),
        |_| true,
        |url| {
            url.contains("gw.local").then(|| {
                Described::default()
                    .with_gateway(true)
                    .with_cluster(Some("office".into()))
                    .with_member(Some("gw-a".into()))
            })
        },
        |_| None,
        1,
    );
    let lan = status
        .edges()
        .iter()
        .find(|e| e.source() == Source::Lan)
        .unwrap();
    assert_eq!(lan.tier(), Tier::Secondary);
    assert_eq!(lan.cluster().as_deref(), Some("office"));
    let configured = status
        .edges()
        .iter()
        .find(|e| e.source() == Source::Configured)
        .unwrap();
    assert_eq!(configured.tier(), Tier::Tertiary);
    let path = status.path().as_ref().unwrap();
    assert_eq!(path.tier(), Tier::Secondary);
    assert_eq!(path.cluster().as_deref(), Some("office"));
    assert_eq!(path.member().as_deref(), Some("gw-a"));
    assert_eq!(status.cluster().as_deref(), Some("office"));
    assert_eq!(
        *status.clusters(),
        vec![ClusterView::new("office".into(), vec!["gw-a".into()])]
    );
    let json = EdgeStatus::found(status.edges().clone(), true, None).to_json();
    assert_eq!(json["path"]["tier"], "secondary");
    assert_eq!(json["edges"][1]["tier"], "tertiary");
}

#[test]
fn an_official_edge_lists_the_others_and_those_that_answer_are_in_reach() {
    let d = Described::parse_described(
        r#"{"role":"hub","officialCluster":"eu","officials":[
            {"cluster":"eu","url":"https://edge2.eu.example/","tunnel":"edge2.eu.example:2333"},
            {"cluster":"us","url":"https://edge1.us.example","tunnel":"edge1.us.example:2333"},
            {"cluster":"bad name","url":"https://x.example","tunnel":"x.example:2333"},
            {"cluster":"us","url":"ftp://y.example","tunnel":"y.example:2333"}]}"#,
    )
    .unwrap();
    assert_eq!(d.official_cluster().as_deref(), Some("eu"));
    assert_eq!(d.officials().len(), 2, "{:?}", *d.officials());
    assert_eq!(*d.officials()[0].url(), "https://edge2.eu.example");
    let status = assemble_with(
        None,
        Some("https://edge1.eu.example"),
        Some("edge1.eu.example:2333"),
        |url| url != "https://edge1.us.example",
        |url| (url == "https://edge1.eu.example").then(|| d.clone()),
        |_| None,
        1,
    );
    let urls: Vec<&str> = status.edges().iter().map(|e| e.url().as_str()).collect();
    assert_eq!(
        urls,
        ["https://edge1.eu.example", "https://edge2.eu.example"]
    );
    assert_eq!(
        status.edges()[1].tunnel().as_deref(),
        Some("edge2.eu.example:2333")
    );
    assert!(status.edges().iter().all(|e| e.tier() == Tier::Tertiary));
}
