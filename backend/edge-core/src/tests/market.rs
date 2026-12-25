//! Which edge trading goes to.

use super::sample::Sample;
use super::support::gateway;
use crate::{MarketGate, OfficialEdgeRequired};
use losos_edge_path::{assemble, Gateway};
use std::string::ToString;

#[test]
fn a_trusted_gateway_is_official_and_opens_the_market() {
    let trusted = Gateway::Trusted {
        owner: "Ada Gateway <ada@example.net>".into(),
        fingerprint: "ABCDEF".into(),
        image: "losos-edge-gateway 0.6.0".into(),
        tls_key: Sample::Pin.as_str().into(),
    };
    let status = assemble(
        Some(&gateway("gw.local:2333")),
        Some("https://losos-edge.example"),
        |_| true,
        |url| (url == Sample::GatewayUrl.as_str()).then(|| trusted.clone()),
        1,
    );
    assert!(status.official());
    assert!(status.edges()[0].official() && !status.edges()[1].official());
    assert!(MarketGate::check(&status).is_ok());
    // The market goes only to the gateway that proved itself, pinned.
    assert_eq!(
        MarketGate::pin(&status, &format!("{}/", Sample::GatewayUrl.as_str())).as_deref(),
        Some(Sample::Pin.as_str())
    );
    assert_eq!(MarketGate::pin(&status, "https://losos-edge.example"), None);
    let doc = status.to_json();
    assert_eq!(doc["official"], true);
    assert_eq!(doc["edges"][0]["gateway"]["state"], "trusted");
    assert_eq!(
        doc["edges"][0]["gateway"]["owner"],
        "Ada Gateway <ada@example.net>"
    );

    let status = assemble(Some(&gateway("gw.local:2333")), None, |_| true, |_| None, 1);
    assert!(status.reachable() && !status.official());
    assert_eq!(MarketGate::check(&status), Err(OfficialEdgeRequired));
    assert!(OfficialEdgeRequired
        .to_string()
        .contains("proves it runs a published LosOS image"));
}
