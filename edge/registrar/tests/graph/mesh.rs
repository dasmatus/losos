//! A box's place on the edge, both ways: registering, heartbeats, relaying,
//! the mesh, its domains and its guest links.

use losos_registrar::hidden::HiddenOpts;
use serde_json::{json, Value};

use crate::common::{claimed_gateway, Edge, MeshFixture, TenantSpec};
use crate::common::{GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

fn boxes() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("mattbox", "mattbox.losos.cfd", GOOD_TOKEN).with_cluster(),
        TenantSpec::new("otherbox", "otherbox.losos.cfd", OTHER_TOKEN),
    ]
}

fn onion() -> String {
    format!("{}.onion", "a".repeat(56))
}

/// An edge that has Tor and I2P names for mattbox.
async fn with_names(tag: &str) -> Edge {
    Edge::start_custom(tag, &boxes(), |opts, dir| {
        let names = json!({ "mattbox": {
            "tor": onion(), "i2p": format!("{}.b32.i2p", "b".repeat(52)),
        }});
        let file = dir.join("addresses.json");
        std::fs::write(file, names.to_string()).expect("the addresses");
        opts.set_hidden(Some(
            HiddenOpts::build()
                .dir(dir.path_str("hidden"))
                .addresses_file(dir.path_str("addresses.json"))
                .http_port(8480)
                .https_port(8481)
                .done(),
        ));
    })
    .await
}

#[tokio::test]
async fn a_box_comes_beats_and_leaves() {
    let edge = Edge::start("graph-box", &boxes()).await;
    let matt = Twin::new(&edge, "mattbox", GOOD_TOKEN);
    let unknown = matt.same("/heartbeat", json!({ "idle": true })).await;
    assert_eq!(unknown.0, 404, "{unknown:?}");

    let hostname = json!({ "hostname": "mattbox.losos.cfd" });
    let (status, registered) = matt.same("/register", hostname).await;
    assert_eq!(status, 200, "{registered}");
    assert!(registered["tunnel_port"].is_number(), "{registered}");
    let stolen = json!({ "hostname": "otherbox.losos.cfd" });
    assert_eq!(matt.same("/register", stolen).await.0, 409);

    let beat = json!({ "idle": true, "load": 10, "llm_mib": 0, "managed": false });
    assert_eq!(
        matt.same("/heartbeat", beat).await,
        (200, json!({ "manages": false }))
    );
    assert_eq!(matt.same("/deregister", json!({})).await.0, 204);
    assert_eq!(matt.same("/heartbeat", json!({})).await.0, 404);
    edge.shutdown().await;
}

#[tokio::test]
async fn a_heartbeat_brings_back_names_and_standbys() {
    let edge = with_names("graph-heartbeat").await;
    let (matt, other) = (
        Twin::new(&edge, "mattbox", GOOD_TOKEN),
        Twin::new(&edge, "otherbox", OTHER_TOKEN),
    );
    for (twin, hostname) in [(&matt, "mattbox.losos.cfd"), (&other, "otherbox.losos.cfd")] {
        let input = json!({ "hostname": hostname });
        assert_eq!(twin.graph("/register", &input).await.0, 200);
    }
    let spare = json!({
        "load": 10, "tls": [], "hive": { "key": "S", "standby": true, "peers": ["H"] },
    });
    other.graph("/heartbeat", &spare).await;
    let busy = json!({
        "load": 300, "tls": ["mattbox.losos.cfd"],
        "hive": { "key": "H", "peers": ["S"] },
    });
    let mut said = Value::Null;
    for _ in 0..100 {
        said = matt.graph("/heartbeat", &busy).await.1;
        if said.get("names").is_some() && said.get("hidden").is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(said["names"], json!(["mattbox.losos.cfd"]), "{said}");
    assert_eq!(said["hidden"]["tor"], json!(onion()), "{said}");
    assert_eq!(said["candidates"], json!(["S"]), "{said}");
    let both = matt.same("/heartbeat", busy).await;
    assert_eq!(both, (200, said));
    edge.shutdown().await;
}

#[tokio::test]
async fn a_local_edge_relays_its_boxes() {
    let spoke = TenantSpec::new("spoke", "spoke.losos.cfd", GOOD_TOKEN);
    let tenants = [spoke.with_relay_zone("spoke.losos.cfd")];
    let edge = Edge::start("graph-relay", &tenants).await;
    let spoke = Twin::new(&edge, "spoke", GOOD_TOKEN);
    let list = json!({ "tenants": [
        { "id": "one", "hostname": "one.spoke.losos.cfd" },
        { "id": "two", "hostname": "two.elsewhere.example", "tls": [] },
    ]});
    let (status, answer) = spoke.same("/relay", list).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(answer["accepted"][0]["id"], "one", "{answer}");
    assert_eq!(answer["refused"][0]["id"], "two", "{answer}");
    edge.shutdown().await;
}

#[tokio::test]
async fn a_box_joins_the_mesh() {
    let mesh = MeshFixture::enabled();
    let edge = Edge::start_with_mesh("graph-join", &boxes(), mesh).await;
    let matt = Twin::new(&edge, "mattbox", GOOD_TOKEN);
    let ask = json!({
        "node_name": "mattbox", "share_compute": true,
        "window_start": "23:00", "window_end": "07:00", "window_tz": "Europe/Berlin",
    });
    let (status, joined) = matt.same("/cluster/join", ask).await;
    assert_eq!(status, 200, "{joined}");
    let ask = json!({ "node_name": "mattbox", "host_vms": true, "host_storage": true });
    matt.same("/cluster/join", ask).await;
    let other = Twin::new(&edge, "otherbox", OTHER_TOKEN);
    let refused = other.same("/cluster/join", json!({ "node_name": "otherbox" }));
    assert_eq!(refused.await.0, 403);
    edge.shutdown().await;
}

#[tokio::test]
async fn only_an_official_edge_makes_a_guest_link() {
    let link = json!({ "call": "0".repeat(32), "invite": "f".repeat(32) });
    let plain = Edge::start("graph-guest", &boxes()).await;
    let matt = Twin::new(&plain, "mattbox", GOOD_TOKEN);
    let refused = matt.same("/calls/guest-link", link.clone()).await;
    assert_eq!(refused, (403, json!("notOfficial")));
    plain.shutdown().await;

    let edge = Edge::start_custom("graph-guest-official", &boxes(), |opts, dir| {
        opts.set_gateway(Some(claimed_gateway(&dir.join("gateway"))));
    })
    .await;
    let matt = Twin::new(&edge, "mattbox", GOOD_TOKEN);
    let (status, made) = matt.same("/calls/guest-link", link).await;
    assert_eq!(status, 200, "{made}");
    assert!(made["url"].is_string(), "{made}");
    edge.shutdown().await;
}

#[tokio::test]
async fn a_box_keeps_its_domains() {
    let ledger = json!({ "sellers": { "mattbox": {
        "payout": "0x7777777777777777777777777777777777777777",
        "box_uuid": "0b1c2d3e-4f50-4617-8899-aabbccddeeff",
    }}});
    let mut tenants = boxes();
    for tenant in &mut tenants {
        tenant.set_market(true);
    }
    let scratch = crate::common::TempDir::new("graph-domains");
    let gateway = Some(claimed_gateway(&scratch.join("gateway")));
    let doh = "http://127.0.0.1:9/dns-query";
    let edge = Edge::start_with_domains("graph-domains", &tenants, &ledger, gateway, doh).await;
    let (matt, other) = (
        Twin::new(&edge, "mattbox", GOOD_TOKEN),
        Twin::new(&edge, "otherbox", OTHER_TOKEN),
    );
    let (_, poor) = other.same("/domains/list", json!({})).await;
    assert_eq!(poor["eligible"], false, "{poor}");
    let domain = json!({ "domain": "box.example.org" });
    let (status, added) = matt.graph("/domains/add", &domain).await;
    assert_eq!(status, 200, "{added}");
    assert_eq!(added["domains"][0]["domain"], "box.example.org", "{added}");
    for _ in 0..100 {
        let (_, seen) = matt.graph("/domains/list", &json!({})).await;
        if seen["domains"][0]["checked_at"].is_number() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    matt.same("/domains/list", json!({})).await;
    let (_, removed) = matt.graph("/domains/remove", &domain).await;
    assert_eq!(removed["domains"], json!([]), "{removed}");
    assert_eq!(matt.same("/domains/remove", domain).await.0, 404);
    assert_eq!(matt.same("/domains/wallet", json!({})).await.0, 200);
    let wrong = json!({ "address": "0x1", "signature": "0x2" });
    assert_eq!(matt.same("/domains/wallet", wrong).await.0, 400);
    edge.shutdown().await;
}
