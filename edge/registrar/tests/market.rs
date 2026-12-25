//! Integration tests for the market's listings, orders and what a paid
//! order becomes.
//!
//! The real routes run on a real socket. Orders are paid in USDC on a
//! stand-in chain ([`common::chain`]) the way a buyer's wallet pays them.
//! What is asserted is what the edge refuses (selling without a payout
//! address, overselling, buying from oneself), what each party can see, and
//! what a paid order becomes: a volume, a backup door, a credit, machines.

pub mod common;
#[path = "market/machine_orders.rs"]
mod machine_orders;
#[path = "market/machine_upload_orders.rs"]
mod machine_upload_orders;
#[path = "market/machine_uploads.rs"]
mod machine_uploads;
#[path = "market/machines.rs"]
mod machines;
#[path = "market/rig.rs"]
mod rig;
#[path = "market/shop.rs"]
mod shop;
#[path = "market/storage_door.rs"]
mod storage_door;
#[path = "market/storage_orders.rs"]
mod storage_orders;

use std::time::Duration;

use common::chain::{start_chain, Chain};
use common::escrow::{pay, personal_sign, set_payout, start_boxes, wallet};
use common::{Edge, MeshFixture, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use losos_registrar::stablecoin::{payout_message, BASE_SEPOLIA};
use serde_json::{json, Value};
use shop::Shop;

const THIRD_TOKEN: &str = "1111222233334444555566667777888811112222333344445555666677778888";

/// The chain the market's USDC network points at.
struct Net {
    chain: Chain,
    base: String,
}

impl Net {
    async fn start() -> Self {
        let (chain, base) = start_chain().await;
        Self { chain, base }
    }
}

fn tenants() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN).with_market(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
        // Authenticates, but the operator never cleared it for the market.
        TenantSpec::new("plain-box", "plain.example", THIRD_TOKEN),
    ]
}

fn auth(id: &str, token: &str) -> Value {
    json!({ "appliance_id": id, "token": token })
}

fn with(mut base: Value, extra: Value) -> Value {
    if let (Some(b), Value::Object(e)) = (base.as_object_mut(), extra) {
        b.extend(e);
    }
    base
}

fn parse(body: &str) -> Value {
    serde_json::from_str(body).unwrap_or_else(|_| panic!("not JSON body"))
}

fn now() -> u64 {
    losos_registrar::market::now_secs()
}

async fn browse(edge: &Edge) -> (u16, Value) {
    let response = edge
        .client()
        .get(format!("{}/market/listings", edge.base()))
        .send()
        .await
        .expect("browse reaches the registrar");
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

/// The seller sets a payout address, and both boxes their escrow keys.
async fn ready_seller(edge: &Edge) -> String {
    start_boxes(edge).await;
    set_payout(edge, 7).await
}

async fn list(edge: &Edge, kind: &str, unit_price: u64, capacity: u64) -> (u16, String) {
    edge.post(
        "/market/listings",
        with(
            auth("seller-box", GOOD_TOKEN),
            json!({ "kind": kind, "unit_price": unit_price, "capacity": capacity }),
        ),
    )
    .await
}

async fn order(edge: &Edge, listing_id: &str, quantity: u64) -> (u16, String) {
    edge.post(
        "/market/orders",
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({ "listing_id": listing_id, "quantity": quantity }),
        ),
    )
    .await
}

const DAY: u64 = 24 * 60 * 60;

async fn close(edge: &Edge, listing_id: &str) -> (u16, String) {
    edge.post(
        "/market/listings/close",
        with(
            auth("seller-box", GOOD_TOKEN),
            json!({ "listing_id": listing_id }),
        ),
    )
    .await
}

/// Every order's clock moved back by `secs`, as if that long had passed.
fn aged(mut ledger: Value, secs: u64) -> Value {
    if let Some(orders) = ledger["orders"].as_object_mut() {
        for o in orders.values_mut() {
            for key in ["created_at", "paid_at", "expires_at"] {
                if let Some(t) = o[key].as_u64() {
                    o[key] = json!(t - secs);
                }
            }
        }
    }
    ledger
}

fn ledger(edge: &Edge) -> Value {
    let raw = std::fs::read(edge.dir().join("market-test.json")).expect("read the ledger");
    serde_json::from_slice(&raw).expect("the ledger is JSON")
}

/// Stop `edge` and start it again on its ledger aged by `secs`, against the
/// same chain: how a test lets a slot run its course.
async fn later(edge: Edge, net: &Net, tag: &str, secs: u64) -> Edge {
    let ledger = aged(ledger(&edge), secs);
    edge.shutdown().await;
    let edge = Edge::start_market_with_state(
        tag,
        &tenants(),
        &net.base,
        MeshFixture::default(),
        &[("seller-box", true)],
        &ledger,
    )
    .await;
    start_boxes(&edge).await;
    edge
}

#[tokio::test]
async fn every_market_route_is_503_when_the_edge_has_no_market() {
    let edge = Edge::start("market-off", &tenants()).await;

    assert_eq!(browse(&edge).await.0, 503);
    for path in ["/market/account", "/market/orders", "/market/listings"] {
        let body = with(
            auth("seller-box", GOOD_TOKEN),
            json!({ "kind": "storage", "unit_price": 100, "capacity": 5,
                    "listing_id": "lst_x", "quantity": 1 }),
        );
        let (status, _) = edge.post(path, body).await;
        assert_eq!(status, 503, "{path}");
    }
    edge.shutdown().await;
}

#[tokio::test]
async fn market_routes_need_a_token_and_the_market_bit() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-auth", &tenants(), &net.base).await;

    let (status, _) = edge
        .post("/market/account", auth("seller-box", OTHER_TOKEN))
        .await;
    assert_eq!(status, 401, "wrong token");
    let (status, _) = edge
        .post("/market/account", auth("nobody", GOOD_TOKEN))
        .await;
    assert_eq!(status, 401, "unknown id answers like a wrong token");
    let (status, body) = edge
        .post("/market/account", auth("plain-box", THIRD_TOKEN))
        .await;
    assert_eq!(status, 403, "{body}");

    let (status, body) = edge
        .post("/market/account", auth("seller-box", GOOD_TOKEN))
        .await;
    assert_eq!(status, 200, "{body}");
    let account = parse(&body);
    assert_eq!(account["fee_bps"], 400);
    assert_eq!(account["currency"], "usd");
    assert_eq!(account["seller_ready"], false);

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn nothing_can_be_listed_until_the_seller_is_ready() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-unready", &tenants(), &net.base).await;

    let (status, body) = list(&edge, "storage", 100, 10).await;
    assert_eq!(status, 409, "no payout address: {body}");
    assert!(body.contains("payout address"), "{body}");

    ready_seller(&edge).await;
    let (status, body) = list(&edge, "storage", 100, 10).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(browse(&edge).await.1.as_array().map(Vec::len), Some(1));

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn listings_are_validated() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-validate", &tenants(), &net.base).await;
    ready_seller(&edge).await;

    assert_eq!(list(&edge, "storage", 0, 10).await.0, 400, "free");
    assert_eq!(list(&edge, "storage", 100, 0).await.0, 400, "empty");
    assert_eq!(
        list(&edge, "storage", 5, 3).await.0,
        400,
        "can never reach 50"
    );
    assert_eq!(
        list(&edge, "storage", u64::MAX, 3).await.0,
        400,
        "absurd price"
    );
    let (status, _) = list(&edge, "teleportation", 100, 10).await;
    assert!(status == 400 || status == 422, "unknown kind: {status}");

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn a_revoked_seller_market_permission_blocks_new_orders() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-revoked-seller", &tenants(), &net.base).await;
    ready_seller(&edge).await;
    let (status, body) = list(&edge, "storage", 100, 10).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"]
        .as_str()
        .expect("listing id")
        .to_string();

    edge.rewrite_tenants(&[
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
        TenantSpec::new("plain-box", "plain.example", THIRD_TOKEN),
    ]);
    assert_eq!(order(&edge, &listing_id, 1).await.0, 404);

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn orders_cannot_oversell_or_buy_from_oneself() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-oversell", &tenants(), &net.base).await;
    ready_seller(&edge).await;
    let (_, body) = list(&edge, "storage", 100, 10).await;
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    let (status, _) = order(&edge, &listing_id, 11).await;
    assert_eq!(status, 409, "more than exists");
    let (status, body) = order(&edge, &listing_id, 6).await;
    assert_eq!(status, 201, "{body}");
    let (status, _) = order(&edge, &listing_id, 5).await;
    assert_eq!(
        status, 409,
        "the rest is held by the first buyer's checkout"
    );
    assert_eq!(order(&edge, &listing_id, 4).await.0, 201);
    assert_eq!(order(&edge, &listing_id, 0).await.0, 400);
    assert_eq!(order(&edge, "lst_missing", 1).await.0, 404);

    let (status, _) = edge
        .post(
            "/market/orders",
            with(
                auth("seller-box", GOOD_TOKEN),
                json!({ "listing_id": listing_id, "quantity": 1 }),
            ),
        )
        .await;
    assert_eq!(status, 400, "self-dealing");

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn a_buyer_cannot_hoard_stock_in_unpaid_checkouts() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-hoard", &tenants(), &net.base).await;
    ready_seller(&edge).await;
    let (_, body) = list(&edge, "storage", 100, 100).await;
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    let mut order_ids = Vec::new();
    for _ in 0..3 {
        let (status, body) = order(&edge, &listing_id, 1).await;
        assert_eq!(status, 201, "{body}");
        order_ids.push(parse(&body)["order_id"].as_str().expect("id").to_string());
    }
    let (status, _) = order(&edge, &listing_id, 1).await;
    assert_eq!(status, 409, "a fourth unpaid checkout");

    // Once the invoices lapse unpaid, the buyer may try again.
    let edge = later(edge, &net, "market-hoard-later", 2 * DAY).await;
    let (status, body) = order(&edge, &listing_id, 1).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(order_ids.len(), 3);

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn closing_a_listing_stops_new_orders_but_keeps_paid_ones() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-close", &tenants(), &net.base).await;
    let seller = ready_seller(&edge).await;
    let (_, body) = list(&edge, "storage", 100, 10).await;
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();
    let (_, body) = order(&edge, &listing_id, 2).await;
    let checkout = parse(&body);
    let order_id = checkout["order_id"].as_str().expect("id").to_string();
    pay_order(&edge, &net, &checkout, &seller, 1).await;

    // Only the seller may close it.
    let (status, _) = edge
        .post(
            "/market/listings/close",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "listing_id": listing_id }),
            ),
        )
        .await;
    assert_eq!(status, 404);
    // Not while a buyer's slot on it runs.
    let (status, body) = close(&edge, &listing_id).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("slot ends"), "{body}");
    assert_eq!(order(&edge, &listing_id, 1).await.0, 201);

    // A month on, it can go.
    let edge = later(edge, &net, "market-close-later", 30 * DAY + 60).await;
    let (status, body) = close(&edge, &listing_id).await;
    assert_eq!(status, 204, "{body}");

    assert_eq!(order(&edge, &listing_id, 1).await.0, 404);
    assert_eq!(browse(&edge).await.1.as_array().map(Vec::len), Some(0));
    let (_, body) = edge
        .post("/market/account", auth("buyer-box", OTHER_TOKEN))
        .await;
    let paid = parse(&body)["purchases"]
        .as_array()
        .expect("purchases")
        .iter()
        .find(|o| o["id"] == order_id.as_str())
        .cloned()
        .expect("the paid order");
    assert_eq!(paid["status"], "paid", "{paid}");

    edge.shutdown().await;
    drop(net);
}

/// List, order and pay for `quantity` units; returns the order id.
async fn buy_paid(edge: &Edge, net: &Net, kind: &str, quantity: u64) -> String {
    let seller = ready_seller(edge).await;
    let (status, body) = list(edge, kind, 100, 100).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();
    let (status, body) = order(edge, &listing_id, quantity).await;
    assert_eq!(status, 201, "{body}");
    let checkout = parse(&body);
    pay_order(edge, net, &checkout, &seller, 1).await;
    checkout["order_id"].as_str().expect("order id").to_string()
}

/// Pay the order `checkout` names as deposit `deposit`.
async fn pay_order(edge: &Edge, net: &Net, checkout: &Value, seller: &str, deposit: u8) {
    pay(edge, &net.chain, &checkout["stablecoin"], seller, deposit).await;
}

async fn buyer_account(edge: &Edge) -> Value {
    let (status, body) = edge
        .post("/market/account", auth("buyer-box", OTHER_TOKEN))
        .await;
    assert_eq!(status, 200, "{body}");
    parse(&body)
}

#[tokio::test]
async fn compute_orders_are_a_credit_and_make_nothing_on_the_mesh() {
    let shop = Shop::open("market-fulfil-compute", true).await;
    buy_paid(shop.edge(), shop.net(), "compute", 12).await;

    tokio::time::sleep(Duration::from_millis(300)).await;
    let account = buyer_account(shop.edge()).await;
    assert_eq!(account["entitlements"]["compute_vcpu_hours"], 12);
    assert_eq!(account["entitlements"]["storage_gib"], 0);
    assert!(account["purchases"][0]["volume"].is_null());
    assert_eq!(shop.mesh().engine().writes(), 0);
    shop.close().await;
}

#[tokio::test]
async fn only_what_an_appliance_shares_on_the_mesh_can_be_sold() {
    let net = Net::start().await;
    // seller-box is enrolled but not sharing compute; buyer-box is not enrolled.
    let edge = Edge::start_market(
        "market-sharing",
        &tenants(),
        &net.base,
        MeshFixture::default(),
        &[("seller-box", false)],
    )
    .await;
    ready_seller(&edge).await;

    let (status, body) = list(&edge, "compute", 100, 10).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("sharing its compute"), "{body}");
    let (status, body) = list(&edge, "storage", 100, 10).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    let (_, body) = edge
        .post("/market/account", auth("seller-box", GOOD_TOKEN))
        .await;
    let seller = parse(&body);
    assert_eq!(seller["can_sell_storage"], true);
    assert_eq!(seller["can_sell_compute"], false);
    let buyer = buyer_account(&edge).await;
    assert_eq!(buyer["can_sell_storage"], false);

    // A box that is not on the mesh cannot list at all, payout or not.
    let (key, address) = wallet(8);
    let signature = personal_sign(&key, &payout_message(BASE_SEPOLIA, &address));
    let payout = json!({ "address": address, "signature": signature });
    let (status, body) = edge
        .post(
            "/market/payout",
            with(auth("buyer-box", OTHER_TOKEN), payout),
        )
        .await;
    assert_eq!(status, 204, "{body}");
    let (status, _) = edge
        .post(
            "/market/listings",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "kind": "storage", "unit_price": 100, "capacity": 10 }),
            ),
        )
        .await;
    assert_eq!(status, 409);

    // The storage listing is on the shelf while sharing, and orderable.
    assert_eq!(browse(&edge).await.1[0]["id"], listing_id.as_str());

    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn revoking_a_sellers_opt_in_takes_their_listings_off_sale() {
    let net = Net::start().await;
    let edge = Edge::start_market(
        "market-revoke",
        &tenants(),
        &net.base,
        MeshFixture::default(),
        &[("seller-box", true)],
    )
    .await;
    ready_seller(&edge).await;
    let (status, body) = list(&edge, "storage", 100, 10).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();
    assert_eq!(browse(&edge).await.1[0]["id"], listing_id.as_str());

    // The operator turns the seller's market bit off; the buyer keeps theirs.
    edge.rewrite_tenants(&[
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ]);

    let (status, shelf) = browse(&edge).await;
    assert_eq!(status, 200);
    assert_eq!(
        shelf,
        json!([]),
        "a revoked seller's listing left the shelf"
    );
    // Off the shelf reads the same as gone: the buyer cannot tell a revoked
    // seller from a closed listing.
    let (status, body) = order(&edge, &listing_id, 1).await;
    assert_eq!(status, 404, "{body}");

    edge.shutdown().await;
    drop(net);
}

const BOX_UUID: &str = "3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31";

/// The box UUID travels with the payout address; anything else is refused
/// before the payout is kept.
#[tokio::test]
async fn the_box_uuid_comes_with_the_payout_address() {
    let net = Net::start().await;
    let edge = Edge::start_with_market("market-box-uuid", &tenants(), &net.base).await;
    let (key, address) = wallet(7);
    let signature = personal_sign(&key, &payout_message(BASE_SEPOLIA, &address));
    let payout = |uuid: &str| {
        with(
            auth("seller-box", GOOD_TOKEN),
            json!({ "address": address, "signature": signature, "box_uuid": uuid }),
        )
    };
    for bad in ["not-a-uuid", "3F2B8C1E-7A4D-4E9B-9C15-0D6A2B7E4F31", ""] {
        let (status, body) = edge.post("/market/payout", payout(bad)).await;
        assert_eq!(status, 400, "{bad}: {body}");
    }
    let (status, body) = edge.post("/market/payout", payout(BOX_UUID)).await;
    assert_eq!(status, 204, "{body}");
    let seller = &ledger(&edge)["sellers"]["seller-box"];
    assert_eq!(seller["box_uuid"], BOX_UUID, "{seller}");
    assert_eq!(seller["payout"], address.as_str(), "{seller}");
    edge.shutdown().await;
    drop(net);
}

#[tokio::test]
async fn an_edge_without_a_market_sells_no_hardware() {
    let edge = Edge::start("market-hardware-off", &tenants()).await;
    let response = edge
        .client()
        .get(format!("{}/market/hardware", edge.base()))
        .send()
        .await
        .expect("reaches the registrar");
    assert_eq!(response.status().as_u16(), 503);
    edge.shutdown().await;
}
