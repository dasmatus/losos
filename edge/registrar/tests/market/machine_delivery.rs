//! A seller has earned something once the machines run, not once Docker has
//! taken them.

use std::time::Duration;

use serde_json::{json, Value};

use crate::common::OTHER_TOKEN;
use crate::rig::Rig;
use crate::{auth, now, with};

/// A machine paid an hour ago that Docker has taken.
fn made_order() -> Value {
    let paid = now() - 3600;
    json!({
        "uploads": { "upl_a": {
            "id": "upl_a", "owner": "buyer-box", "name": "mine", "token": "t",
            "created_at": paid, "size": 4096, "virtual_size": 4096,
        }},
        "orders": { "ord_aaaabbbbccccddddeeeeffff": {
            "id": "ord_aaaabbbbccccddddeeeeffff",
            "listing_id": "lst_000000000000000000000000",
            "buyer": "buyer-box",
            "seller": "seller-box",
            "kind": "vm",
            "quantity": 1,
            "unit_price": 900,
            "amount": 900,
            "fee": 450,
            "currency": "usd",
            "status": "paid",
            "created_at": paid,
            "paid_at": paid,
            "expires_at": paid + 30 * 24 * 3600,
            "vm": {
                "image": "upl_a",
                "name": "web",
                "created": true,
                "places": [{ "slot": 0, "edge_port": 24000 }],
            },
        }},
    })
}

/// Whether the edge's ledger says every replica of the order ran.
fn ran(rig: &Rig) -> bool {
    let raw = std::fs::read(rig.edge().dir().join("market-test.json")).expect("the ledger");
    let ledger: Value = serde_json::from_slice(&raw).expect("JSON");
    ledger["orders"]["ord_aaaabbbbccccddddeeeeffff"]["vm"]["ran"] == true
}

/// What the edge answers when the buyer removes the order's image.
async fn remove_image(rig: &Rig) -> u16 {
    let ask = with(
        auth("buyer-box", OTHER_TOKEN),
        json!({ "upload_id": "upl_a" }),
    );
    let path = "/market/vm-images/remove";
    rig.edge().post(path, ask).await.0
}

/// How often the edge has asked what the machines do.
fn asked(rig: &Rig) -> usize {
    let state = rig.engine().state();
    let calls = state.calls().iter();
    calls.filter(|call| call.contains("/tasks")).count()
}

#[tokio::test]
async fn a_machine_that_never_starts_is_not_delivered() {
    let service = json!({
        "Name": "vm-aaaabbbbcccc-0",
        "Labels": { "stuck": true },
        "Mode": { "Replicated": { "Replicas": 1 } },
    });
    let rig = Rig::seeded("vm-stuck", 1 << 20, Some(made_order()), vec![service]).await;
    assert!(rig.edge().wait_for(|| asked(&rig) > 1).await);
    assert!(!ran(&rig), "delivered though it never ran");
    assert_eq!(remove_image(&rig).await, 409, "it may still be copying");

    rig.engine().state().services_mut()[0]["Labels"] = json!({});
    assert!(rig.edge().wait_for(|| ran(&rig)).await);
    assert_eq!(remove_image(&rig).await, 204);
    // Once it ran, nothing asks again.
    tokio::time::sleep(Duration::from_millis(200)).await;
    let settled = asked(&rig);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(asked(&rig), settled);
    rig.end().await;
}

#[tokio::test]
async fn a_box_that_joins_again_keeps_its_machines() {
    let mut ledger = made_order();
    ledger["orders"]["ord_aaaabbbbccccddddeeeeffff"]["vm"]["ran"] = json!(true);
    let rig = Rig::seeded("vm-rejoin", 1 << 20, Some(ledger), Vec::new()).await;
    rig.join(true).await;
    let named =
        || rig.engine().state().nodes()[0]["Spec"]["Labels"]["losos.appliance"] == "seller-box";
    assert!(rig.edge().wait_for(named).await, "no order starts or stops");
    rig.end().await;
}
