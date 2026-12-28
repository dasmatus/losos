//! The market's goods, both ways: listings, orders, hardware, machine
//! images and jobs.

use losos_registrar::vms::{Shape, VmOpts};
use serde_json::{json, Value};

use crate::common::chain::start_chain;
use crate::common::escrow::{set_payout, wallet};
use crate::common::{Edge, Mesh, MeshFixture, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

fn boxes() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN)
            .with_market()
            .with_cluster(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ]
}

async fn start(tag: &str) -> (Edge, Mesh) {
    let (_, url) = start_chain().await;
    let mesh = Mesh::start(true).await;
    let on_mesh = mesh.options();
    let joinable = MeshFixture::enabled();
    let edge = Edge::start_market_tweaked(tag, &boxes(), &url, joinable, move |opts, dir| {
        on_mesh(opts);
        let market = opts.market_mut().as_mut().expect("the market is on");
        market.set_vms(Some(
            VmOpts::build()
                .catalogue(None)
                .shape(Shape::default())
                .edge_ports((24000, 24999))
                .emulate(false)
                .upload_dir(dir.path_str("vm-images"))
                .max_upload_bytes(1024)
                .fetch_base("https://register.example.test".to_string())
                .domain(Some("vms.example.test".to_string()))
                .done(),
        ));
    })
    .await;
    (edge, mesh)
}

#[tokio::test]
async fn a_listing_is_sold_and_closed() {
    let (edge, mesh) = start("graph-market").await;
    let (seller, buyer) = (
        Twin::new(&edge, "seller-box", GOOD_TOKEN),
        Twin::new(&edge, "buyer-box", OTHER_TOKEN),
    );
    let shares = json!({ "node_name": "seller-box", "host_storage": true });
    assert_eq!(seller.same("/cluster/join", shares).await.0, 200);
    assert_eq!(seller.same_get("/market/listings").await, (200, json!([])));
    set_payout(&edge, 1).await;
    for (twin, seed) in [(&seller, 201), (&buyer, 202)] {
        let keys = json!({ "evm": wallet(seed).1 });
        let told = twin.same("/market/escrow/decisions", keys).await;
        assert_eq!(told, (200, json!([])));
    }
    let offer = json!({ "kind": "storage", "unit_price": 500, "capacity": 10 });
    let (status, made) = seller
        .same_but("/market/listings", offer, &["listing_id"])
        .await;
    assert_eq!(status, 200, "{made}");
    let (_, listed) = buyer.same_get("/market/listings").await;
    assert_eq!(listed.as_array().map(Vec::len), Some(2), "{listed}");

    let id = made["listing_id"].clone();
    let order = json!({ "listing_id": id, "quantity": 2 });
    let fresh = ["order_id", "order_id_hash", "pay_before", "deadline"];
    let (status, invoice) = buyer.same_but("/market/orders", order, &fresh).await;
    assert_eq!(status, 200, "{invoice}");
    let (_, ledger) = buyer.same("/market/account", json!({})).await;
    let bought = ledger["purchases"].as_array().map(Vec::len);
    assert_eq!(bought, Some(2), "each way ordered once: {ledger}");
    seller.same("/market/account", json!({})).await;

    let greedy = json!({ "listing_id": id, "quantity": 1000 });
    assert!(buyer.same("/market/orders", greedy).await.0 >= 400);
    let close = json!({ "listing_id": id });
    assert_eq!(seller.same("/market/listings/close", close).await.0, 204);
    let gone = json!({ "listing_id": "nope" });
    assert_eq!(seller.same("/market/listings/close", gone).await.0, 404);
    edge.shutdown().await;
    drop(mesh);
}

#[tokio::test]
async fn hardware_is_shown_and_ordered() {
    let (edge, mesh) = start("graph-hardware").await;
    let buyer = Twin::new(&edge, "buyer-box", OTHER_TOKEN);
    let (status, shown) = buyer.same_get("/market/hardware").await;
    assert_eq!(status, 200, "{shown}");
    let ship = json!({
        "name": "Jana", "street": "Hlavna 1", "city": "Bratislava",
        "postal": "81101", "country": "SK",
    });
    let order = json!({
        "items": [{ "sku": "box", "quantity": 1 }], "ship": ship,
        "from": "0x7777777777777777777777777777777777777777",
    });
    let (status, invoice) = buyer
        .same_but("/market/hardware/orders", order, &["order_id"])
        .await;
    assert_eq!(status, 200, "{invoice}");
    let paid = json!({ "order_id": invoice["order_id"], "tx": "0x00" });
    assert!(buyer.same("/market/hardware/pay", paid).await.0 >= 400);
    edge.shutdown().await;
    drop(mesh);
}

#[tokio::test]
async fn machine_images_are_shown_reserved_and_removed() {
    let (edge, mesh) = start("graph-images").await;
    let buyer = Twin::new(&edge, "buyer-box", OTHER_TOKEN);
    let (status, shown) = buyer.same_get("/market/vm-images").await;
    assert_eq!(status, 200, "{shown}");
    let ask = json!({ "name": "mine", "efi": true });
    let fresh = ["upload_id", "upload_path"];
    let (status, ticket) = buyer
        .same_but("/market/vm-images/ticket", ask, &fresh)
        .await;
    assert_eq!(status, 200, "{ticket}");
    let (_, ledger) = buyer.same("/market/account", json!({})).await;
    assert_eq!(ledger["uploads"].as_array().map(Vec::len), Some(2));
    let remove = json!({ "upload_id": ticket["upload_id"] });
    let removed = buyer.graph("/market/vm-images/remove", &remove).await;
    assert_eq!(removed.0, 204);
    assert_eq!(buyer.same("/market/vm-images/remove", remove).await.0, 404);
    let (_, ledger) = buyer.same("/market/account", json!({})).await;
    assert_eq!(ledger["uploads"].as_array().map(Vec::len), Some(1));
    buyer.same("/market/vms/status", json!({})).await;
    edge.shutdown().await;
    drop(mesh);
}

#[tokio::test]
async fn an_edge_without_jobs_refuses_one_the_same_way() {
    let (edge, mesh) = start("graph-jobs").await;
    let buyer = Twin::new(&edge, "buyer-box", OTHER_TOKEN);
    let rent = json!({ "image": "busybox", "vcpu": 1, "memoryMib": 64, "maxSeconds": 60 });
    let calls: [(&str, Value); 4] = [
        ("/market/compute/rent", rent),
        ("/market/compute/jobs", json!({})),
        ("/market/compute/jobs/logs", json!({ "job": "nope" })),
        ("/market/compute/jobs/stop", json!({ "job": "nope" })),
    ];
    for (path, input) in calls {
        assert!(buyer.same(path, input).await.0 >= 400, "{path}");
    }
    edge.shutdown().await;
    drop(mesh);
}
