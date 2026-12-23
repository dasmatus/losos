//! A seller has earned something once the machines run, not once Docker has
//! taken them.

use std::time::Duration;

use serde_json::{json, Value};

use crate::now;
use crate::rig::Rig;

/// A machine paid an hour ago that Docker has taken.
fn made_order() -> Value {
    let paid = now() - 3600;
    json!({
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
                "image": "debian-13",
                "name": "web",
                "created": true,
                "places": [{ "slot": 0, "edge_port": 24000 }],
            },
        }},
    })
}

/// Whether the edge's ledger says every replica of the order ran.
fn ran(rig: &Rig) -> bool {
    let raw = std::fs::read(rig.edge.dir.join("market-test.json")).expect("the ledger");
    let ledger: Value = serde_json::from_slice(&raw).expect("JSON");
    ledger["orders"]["ord_aaaabbbbccccddddeeeeffff"]["vm"]["ran"] == true
}

/// How often the edge has asked what the machines do.
fn asked(rig: &Rig) -> usize {
    let state = rig.engine.state();
    let calls = state.calls.iter();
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
    assert!(rig.edge.wait_for(|| asked(&rig) > 1).await);
    assert!(!ran(&rig), "delivered though it never ran");

    rig.engine.state().services[0]["Labels"] = json!({});
    assert!(rig.edge.wait_for(|| ran(&rig)).await);
    // Once it ran, nothing asks again.
    tokio::time::sleep(Duration::from_millis(200)).await;
    let settled = asked(&rig);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(asked(&rig), settled);
    rig.end().await;
}
