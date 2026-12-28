//! `POST /manage/api/graphql`: the same answers and refusals as the manage
//! page's JSON routes, for the holder of the manage key alone.

mod graph_gateway;
use graph_gateway::Gateway;
mod graph_changes;
mod graph_refusals;
mod graph_routes;

use serde_json::{json, Value};

use super::common;
use super::{get, TOKEN};

#[tokio::test]
async fn the_boxes_and_the_statistics_are_the_same_both_ways() {
    let gateway = Gateway::start().await;
    let (status, body) = gateway
        .edge()
        .register("office-box", "office-box.example.test", TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");

    let query = "{ boxes { boxes { id hostname seenAgoSecs managed } } }";
    let mut asked = gateway.field("boxes", query, json!({})).await;
    let mut route = gateway.route("/manage/api/boxes").await;
    for said in [&mut asked, &mut route] {
        // A second may pass between the two.
        assert!(said["boxes"][0]["seenAgoSecs"].take().is_u64(), "{said}");
    }
    assert_eq!(asked["boxes"][0]["id"], "office-box");
    assert_eq!(asked, route);

    let query = Gateway::whole_statistics();
    let mut asked = Value::Null;
    for _ in 0..50 {
        asked = gateway.field("statistics", query, json!({})).await;
        if asked["routes"][0]["host"].is_string() {
            break;
        }
        // Nothing read yet is an answer too, with its reason.
        assert!(asked["available"] == true || asked["reason"].is_string());
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(asked["codes"]["2xx"], 40.0, "{asked}");
    let route = gateway.route("/manage/api/statistics").await;
    assert_eq!(Gateway::known(asked), Gateway::known(route));
    gateway.shutdown().await;
}

#[tokio::test]
async fn the_gateways_settings_are_the_same_both_ways() {
    let gateway = Gateway::start().await;
    let empty = gateway.same_gateway().await;
    assert_eq!(empty["passport"]["claimed"], true, "{empty}");

    let measured = json!({ "version": 1,
        "passport": { "statement": "s", "signature": "g", "key": "k" },
        "fees": { "losos_bps": 200, "owner_bps": 200, "losos": {} },
        "edge": {
        "heartbeat_ttl_secs": 600, "market": { "fee_bps": 50, "currency": "eur" },
    }});
    let main = json!([{
        "site": "acme", "gateway": "gw-a", "cluster": null, "boxes": 2, "tier": "primary",
    }]);
    std::fs::write(
        gateway.edge().dir().join("gateway/measured-settings.json"),
        measured.to_string(),
    )
    .unwrap();
    std::fs::write(
        gateway.edge().dir().join("main-cluster.json"),
        main.to_string(),
    )
    .unwrap();
    let full = gateway.same_gateway().await;
    assert_eq!(full["edge"]["measured"]["market"]["fee_bps"], 50, "{full}");
    assert_eq!(full["main"], main, "{full}");
    gateway.shutdown().await;
}
