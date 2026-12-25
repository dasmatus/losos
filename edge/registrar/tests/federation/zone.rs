//! Narrowing what a local edge may relay.

use super::{relay_body, SPOKE_TOKEN, ZONE};
use crate::common::{Edge, TenantSpec};
use serde_json::json;

/// The operator narrows the zone: a relayed box that no longer fits is
/// dropped on the next reconcile, with no new `/relay` call.
#[tokio::test]
async fn narrowing_the_zone_drops_relayed_boxes_on_the_next_tick() {
    let hub = Edge::start(
        "hub-zone-change",
        &[TenantSpec::new("acme", "acme.losos.cfd", SPOKE_TOKEN).with_relay_zone(ZONE)],
    )
    .await;
    let (status, _) = hub
        .post(
            "/relay",
            relay_body(json!([{ "id": "mattbox", "hostname": "mattbox.acme.losos.cfd" }])),
        )
        .await;
    assert_eq!(status, 200);
    assert!(
        hub.wait_for(|| hub
            .tunnel_json()
            .is_some_and(|t| t.contains("acme.mattbox")))
            .await
    );
    hub.rewrite_tenants(&[
        TenantSpec::new("acme", "acme.losos.cfd", SPOKE_TOKEN).with_relay_zone("other.losos.cfd")
    ]);
    assert!(
        hub.wait_for(|| hub
            .tunnel_json()
            .is_some_and(|t| !t.contains("acme.mattbox")))
            .await,
        "{:?}",
        hub.tunnel_json()
    );
    hub.shutdown().await;
}
