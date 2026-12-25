//! What a paid storage order becomes on the mesh, and what is left of it
//! when its month is over.

use std::time::Duration;

use serde_json::json;

use super::common::{Mesh, OTHER_TOKEN};
use super::shop::Shop;
use super::{buy_paid, buyer_account, now};

#[tokio::test]
async fn a_paid_order_becomes_a_server_beside_a_volume_on_the_sellers_box() {
    let shop = Shop::open("storage-made", true).await;
    let order_id = buy_paid(shop.edge(), shop.net(), "storage", 5).await;
    let account = shop.delivered().await;
    let volume = order_id.replace('_', "-");
    let order = &account["purchases"][0];
    assert_eq!(order["volume"], volume);
    assert_eq!(account["entitlements"]["storage_gib"], 5);
    let expires = order["expires_at"].as_u64().expect("an end");
    let month = 30 * 24 * 3600;
    assert!(expires > now() + month - 60 && expires <= now() + month);

    {
        let state = shop.mesh().engine().state();
        let spec = &state.services()[0];
        assert_eq!(spec["Name"], format!("rest-{volume}"));
        let task = &spec["TaskTemplate"];
        assert_eq!(
            task["Placement"]["Constraints"],
            json!(["node.labels.losos.appliance==seller-box"])
        );
        let mount = &task["ContainerSpec"]["Mounts"][0];
        assert_eq!(mount["Source"], volume);
        let driver = &mount["VolumeOptions"]["DriverConfig"]["Options"];
        assert_eq!(driver["size"], "5G");
        assert_eq!(state.secrets()[0]["Name"], spec["Name"]);
        // The box is told which node is the seller's before it gets work.
        let node = &state.nodes()[0]["Spec"]["Labels"];
        assert_eq!(node["losos.appliance"], "seller-box");
    }
    // Made once: later passes only ask it whether it is there.
    let writes = shop.mesh().engine().writes();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(shop.mesh().engine().writes(), writes);
    shop.close().await;
}

#[tokio::test]
async fn storage_is_delivered_only_once_its_server_answers() {
    let shop = Shop::open("storage-silent", false).await;
    buy_paid(shop.edge(), shop.net(), "storage", 2).await;
    assert!(
        shop.edge()
            .wait_for(|| shop.mesh().engine().writes() == 1)
            .await
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    let account = buyer_account(shop.edge()).await;
    assert_eq!(account["purchases"][0]["status"], "paid");
    assert!(account["purchases"][0]["volume"].is_null());

    shop.mesh().answer(true);
    shop.delivered().await;
    shop.close().await;
}

#[tokio::test]
async fn a_mesh_that_refuses_is_asked_again_and_the_payment_stays() {
    let shop = Shop::open("storage-refused", true).await;
    shop.mesh().engine().state().set_refuses(true);
    buy_paid(shop.edge(), shop.net(), "storage", 3).await;
    assert!(
        shop.edge()
            .wait_for(|| shop.mesh().engine().writes() > 1)
            .await
    );
    let account = buyer_account(shop.edge()).await;
    assert_eq!(account["purchases"][0]["status"], "paid");
    assert!(account["purchases"][0]["volume"].is_null());
    assert_eq!(account["entitlements"]["storage_gib"], 3);

    shop.mesh().engine().state().set_refuses(false);
    shop.delivered().await;
    // Every try used the same place and the same secret.
    assert_eq!(shop.mesh().engine().state().services().len(), 1);
    shop.close().await;
}

#[tokio::test]
async fn a_lapsed_volume_keeps_its_units_until_its_service_is_removed() {
    let mesh = Mesh::start(true).await;
    mesh.engine()
        .state()
        .set_services(vec![Shop::lapsed_service()]);
    let ledger = Shop::lapsed("made", "");
    let shop = Shop::on("storage-lapsed", mesh, &ledger, None).await;
    let off = || {
        let state = shop.mesh().engine().state();
        state.services()[0]["Mode"]["Replicated"]["Replicas"] == 0
    };
    assert!(shop.edge().wait_for(off).await, "the server still runs");
    // The buyer's data is still on the seller's disk.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(shop.mesh().engine().state().services().len(), 1);
    assert_eq!(shop.shelf().await, [] as [u64; 0]);

    // The operator removes it; the next pass returns the units.
    shop.mesh().engine().state().services_mut().clear();
    let sold_again = || async { shop.shelf().await == [10] };
    assert!(shop.edge().wait_for_async(sold_again).await);
    shop.close().await;
}

#[tokio::test]
async fn a_volume_that_went_silent_is_paid_back() {
    let ledger = json!({ "sellers": {}, "listings": {}, "orders": {} });
    let mesh = Mesh::start(true).await;
    let shop = Shop::on("storage-health", mesh, &ledger, Some(2)).await;
    buy_paid(shop.edge(), shop.net(), "storage", 5).await;
    let up = |order: &serde_json::Value| order["volume_ok"] == true;
    shop.bought("the volume to be seen up", up).await;

    // Inside the operator's limit the slot ends and the buyer is made whole,
    // the way an offline box is: the whole deposit back, or a split.
    shop.mesh().answer(false);
    let account = shop.bought("the refund", is_refunded).await;
    let order = &account["purchases"][0];
    if order["escrow"]["step"] == "split" {
        let back = order["escrow"]["refund"].as_u64().expect("a share");
        assert!(back > 0 && back < order["amount"].as_u64().expect("an amount"));
    }
    shop.close().await;
}

/// A purchase paid back because its volume went silent.
fn is_refunded(order: &serde_json::Value) -> bool {
    let step = &order["escrow"]["step"];
    order["escrow"]["reason"] == "volumeDown" && (step == "refund" || step == "split")
}

#[tokio::test]
async fn a_box_without_its_tunnel_is_silent_and_an_edge_without_its_own_cannot_tell() {
    let ledger = json!({ "sellers": {}, "listings": {}, "orders": {} });
    let mesh = Mesh::start(true).await;
    let mut shop = Shop::on("storage-unlinked", mesh, &ledger, Some(2)).await;
    buy_paid(shop.edge(), shop.net(), "storage", 5).await;
    shop.delivered().await;
    let (status, body) = shop
        .edge()
        .register("buyer-box", "buyer.example", OTHER_TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");

    // The edge's own tunnel is down too: nobody's fault.
    shop.mesh_mut().close_tunnel();
    shop.mesh().unlink();
    tokio::time::sleep(Duration::from_secs(4)).await;
    let account = buyer_account(shop.edge()).await;
    assert!(!is_refunded(&account["purchases"][0]));

    // With the tunnel there, a shut port is the seller's doing.
    shop.mesh_mut().open_tunnel().await;
    shop.bought("the refund", is_refunded).await;
    shop.close().await;
}
