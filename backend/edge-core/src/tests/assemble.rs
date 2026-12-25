//! What a scan puts together from the LAN and the configured URL.

use super::support::browse;
use losos_edge_path::{assemble, Edge, Source};
use serde_json::Value;

#[test]
fn a_candidate_counts_only_when_its_health_answers() {
    let status = assemble(
        Some(&browse()),
        Some("https://losos-edge.example/"),
        |_| false,
        |_| None,
        7,
    );
    assert!(!status.reachable());
    assert_eq!(*status.edges(), [] as [Edge; 0]);
    assert!(status.lan_searched());
    assert_eq!(
        status.configured_url().as_deref(),
        Some("https://losos-edge.example")
    );
    assert_eq!(status.checked_at(), Some(7));

    let status = assemble(
        Some(&browse()),
        Some("https://losos-edge.example"),
        |url| url == "http://edge.local:8443",
        |_| None,
        8,
    );
    assert!(status.reachable());
    assert_eq!(status.edges().len(), 1);
    assert_eq!(*status.edges()[0].name(), "edge demo");
    assert_eq!(status.edges()[0].source(), Source::Lan);
}

#[test]
fn the_configured_edge_is_named_by_its_host_and_listed_after_the_lan() {
    let status = assemble(
        Some(&browse()),
        Some("https://losos-edge.example"),
        |_| true,
        |_| None,
        1,
    );
    assert_eq!(status.edges().len(), 2);
    assert_eq!(*status.edges()[1].name(), "losos-edge.example");
    assert_eq!(status.edges()[1].source(), Source::Configured);
    // The same edge on both roads is one edge.
    let status = assemble(
        Some(&browse()),
        Some("http://edge.local:8443/"),
        |_| true,
        |_| None,
        1,
    );
    assert_eq!(status.edges().len(), 1);
}

#[test]
fn a_lan_that_could_not_be_searched_says_so() {
    let status = assemble(None, None, |_| true, |_| None, 1);
    assert!(!status.lan_searched());
    assert!(!status.reachable());
    assert_eq!(*status.configured_url(), None);
    let doc = status.to_json();
    assert_eq!(doc["lanSearched"], false);
    assert_eq!(doc["configuredUrl"], Value::Null);
}

#[test]
fn with_no_configured_url_the_box_uses_only_the_lan() {
    let status = assemble(Some(&browse()), None, |_| true, |_| None, 1);
    assert!(status.reachable());
    assert!(status.lan_searched());
    assert_eq!(*status.configured_url(), None);
    assert_eq!(status.edges().len(), 1);
    assert_eq!(status.edges()[0].source(), Source::Lan);
    assert_eq!(*status.edges()[0].url(), "http://edge.local:8443");
    let path = status.path().as_ref().expect("a LAN path");
    assert_eq!(path.source(), Source::Lan);
    assert_eq!(*path.url(), "http://edge.local:8443");
    for e in status.edges() {
        assert!(
            !e.url().contains("dasmat") && !e.url().contains("register."),
            "a missing registrarUrl must not invent a host, got {}",
            e.url()
        );
    }
    let blank = assemble(Some(&browse()), Some("  "), |_| true, |_| None, 1);
    assert_eq!(*blank.configured_url(), None);
    assert!(blank.edges().iter().all(|e| e.source() == Source::Lan));
}
