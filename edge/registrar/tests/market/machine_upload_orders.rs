//! A machine made from the buyer's own disk image.

use serde_json::json;

use super::common::OTHER_TOKEN;
use super::machine_uploads::{put, qcow2};
use super::rig::{told, Rig};
use super::{auth, list, parse, pay_order, ready_seller, with};

#[tokio::test]
async fn a_replica_of_an_upload_imports_it_from_the_edge() {
    let rig = Rig::start("vm-upload-order", 64 * 1024).await;
    let edge = rig.edge();
    let seller = ready_seller(edge).await;
    rig.join(true).await;
    let (_, body) = list(edge, "vm", 500, 2).await;
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    let (_, body) = edge
        .post(
            "/market/vm-images/ticket",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "name": "mine", "efi": true }),
            ),
        )
        .await;
    let ticket_view = parse(&body);
    let upload_id = ticket_view["upload_id"].as_str().expect("id").to_string();
    let path = ticket_view["upload_path"]
        .as_str()
        .expect("path")
        .to_string();
    // Someone else's upload is not an image this buyer can order.
    let order_body = |id: &str| {
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({ "listing_id": listing_id, "quantity": 1, "image": id, "name": "own" }),
        )
    };
    let (status, _) = edge.post("/market/orders", order_body(&upload_id)).await;
    assert_eq!(status, 400, "an upload with no file yet");
    assert_eq!(put(edge, &path, qcow2(30 << 30, 4096)).await.0, 201);

    let (status, body) = edge.post("/market/orders", order_body(&upload_id)).await;
    assert_eq!(status, 201, "{body}");
    let checkout = parse(&body);
    // Still being set up: the image cannot be removed from under it.
    let (status, _) = edge
        .post(
            "/market/vm-images/remove",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "upload_id": upload_id }),
            ),
        )
        .await;
    assert_eq!(status, 409);
    pay_order(edge, rig.net(), &checkout, &seller, 1).await;
    rig.made().await;

    let machine = told(&rig.engine().state().services()[0]);
    let source = machine["source"]["http"].as_str().expect("http source");
    assert!(source.starts_with("https://register.example.test/market/vm-images/fetch/"));
    // The disk is at least the image's virtual size.
    assert_eq!(machine["disk_gib"], 30);
    assert_eq!(machine["efi"], true);
    rig.end().await;
}
