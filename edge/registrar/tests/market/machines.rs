//! What the edge offers, and what becomes of machines nobody pays for.

use serde_json::{json, Value};

use super::common::Edge;
use super::rig::Rig;
use super::{buyer_account, now, Net};

#[path = "machine_delivery.rs"]
mod delivery;

/// An order for two machines paid 40 days ago, as the ledger keeps it.
fn lapsed_order(order_id: &str) -> Value {
    let paid = now() - 40 * 24 * 3600;
    json!({
        "orders": { order_id: {
            "id": order_id,
            "listing_id": "lst_000000000000000000000000",
            "buyer": "buyer-box",
            "seller": "seller-box",
            "kind": "vm",
            "quantity": 2,
            "unit_price": 900,
            "amount": 1800,
            "fee": 900,
            "currency": "usd",
            "status": "paid",
            "created_at": paid,
            "paid_at": paid,
            "expires_at": paid + 30 * 24 * 3600,
            "vm": {
                "image": "debian-13",
                "name": "old",
                "created": true,
                "halted": false,
                "places": [
                    { "slot": 0, "edge_port": 24000 },
                    { "slot": 1, "edge_port": 24001 },
                ],
            },
        }},
    })
}

#[tokio::test]
async fn a_lapsed_machine_order_is_switched_off_and_keeps_its_disks() {
    let stem = "vm-aaaabbbbcccc";
    let service = |n: u8| {
        json!({
            "Name": format!("{stem}-{n}"),
            "Mode": { "Replicated": { "Replicas": 1 } },
        })
    };
    let ledger = lapsed_order("ord_aaaabbbbccccddddeeeeffff");
    let running = vec![service(0), service(1)];
    let rig = Rig::seeded("vm-lapse", 1 << 20, Some(ledger), running).await;
    rig.engine().state().set_lingers(true);

    let edge = rig.edge();
    let off = || rig.engine().writes() == 2;
    assert!(
        edge.wait_for(off).await,
        "{:?}",
        rig.engine().state().calls()
    );
    // The guests take their time, and hold their places until they are off.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let account = buyer_account(edge).await;
    assert_eq!(account["purchases"][0]["vm"]["halted"], false);
    rig.engine().state().set_lingers(false);
    for _ in 0..100 {
        if buyer_account(edge).await["purchases"][0]["vm"]["halted"] == true {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    for service in rig.engine().state().services() {
        assert_eq!(service["Mode"]["Replicated"]["Replicas"], 0);
    }
    let calls = rig.engine().state().calls().join("\n");
    assert!(!calls.contains("DELETE"), "nothing is deleted: {calls}");
    // A machine that is off is not published.
    let routed = || edge.traefik_yaml().is_none();
    assert!(edge.wait_for(routed).await, "{:?}", edge.traefik_yaml());
    let account = buyer_account(edge).await;
    assert_eq!(account["purchases"][0]["vm"]["halted"], true);
    assert_eq!(account["entitlements"]["vm_replicas"], 0);
    rig.end().await;
}

#[tokio::test]
async fn the_catalogue_is_public_and_needs_machines_on() {
    let net = Net::start().await;
    let plain = Edge::start_with_market("vm-catalogue-off", &super::tenants(), &net.base).await;
    let catalogue = |edge: &Edge| {
        edge.client()
            .get(format!("{}/market/vm-images", edge.base()))
            .send()
    };
    let response = catalogue(&plain).await.expect("an answer");
    assert_eq!(response.status().as_u16(), 503);
    plain.shutdown().await;

    let rig = Rig::start("vm-catalogue", 1 << 30).await;
    let response = catalogue(rig.edge()).await.expect("an answer");
    assert_eq!(response.status().as_u16(), 200);
    let offered: Value = response.json().await.expect("JSON");
    assert_eq!(offered["fee_bps"], 5000);
    assert_eq!(offered["published"], true);
    let mut images = offered["images"].as_array().expect("images").iter();
    let losos = images.find(|image| image["id"] == "losos");
    let losos = losos.expect("LosOS is offered");
    assert_eq!(losos["efi"], true);
    assert_eq!(losos["memory_mib"], 4096);
    // The page picks a system, not a mirror: no source URL leaves the edge.
    assert!(!offered.to_string().contains("https://"));
    assert!(!offered.to_string().contains("docker://"));
    rig.end().await;
}
