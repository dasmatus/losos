//! Integration tests for the market's listings, orders and what a paid
//! order becomes.
//!
//! The real routes run on a real socket. Orders are paid in USDC on a
//! stand-in chain ([`common::chain`]) the way a buyer's wallet pays them.
//! What is asserted is what the edge refuses (selling without a payout
//! address, overselling, buying from oneself), what each party can see, and
//! what a paid order becomes: a claim, a backup door, a credit, machines.

mod common;

use std::time::Duration;

use axum::Router;
use common::chain::{start_chain, Chain};
use common::escrow::{pay, personal_sign, set_payout, start_boxes, wallet};
use common::{Edge, KubeStub, MeshFixture, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use losos_registrar::stablecoin::{payout_message, BASE_SEPOLIA};
use serde_json::{json, Value};
use tokio::sync::oneshot;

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

    async fn shutdown(self) {}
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
    if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            b.insert(k.clone(), v.clone());
        }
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
        .client
        .get(format!("{}/market/listings", edge.base))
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
    let raw = std::fs::read(edge.dir.join("market-test.json")).expect("read the ledger");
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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

/// Poll the buyer's account until `purchases[0].volume` is set.
async fn wait_for_volume(edge: &Edge) -> Value {
    for _ in 0..100 {
        let account = buyer_account(edge).await;
        if !account["purchases"][0]["volume"].is_null() {
            return account;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the volume was never provisioned");
}

#[tokio::test]
async fn a_paid_storage_order_becomes_a_claim_in_the_buyers_namespace() {
    let net = Net::start().await;
    let kube = KubeStub::expecting_bearer(201, common::KUBE_TOKEN).await;
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-storage",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    let order_id = buy_paid(&edge, &net, "storage", 5).await;

    let account = wait_for_volume(&edge).await;
    let claim = order_id.replace('_', "-");
    assert_eq!(
        account["purchases"][0]["volume"],
        format!("market-buyer-box/{claim}").as_str()
    );
    assert_eq!(account["entitlements"]["storage_gib"], 5);
    assert_eq!(account["entitlements"]["compute_vcpu_hours"], 0);
    let expires = account["purchases"][0]["expires_at"]
        .as_u64()
        .expect("expiry");
    let thirty_days = 30 * 24 * 3600;
    assert!(expires > now() + thirty_days - 60 && expires <= now() + thirty_days);
    assert_eq!(account["purchases"][0]["expired"], false);

    let bodies = kube.bodies();
    let namespace = bodies
        .iter()
        .find(|(k, _)| k == "POST /api/v1/namespaces")
        .expect("a namespace was created");
    assert_eq!(namespace.1["metadata"]["name"], "market-buyer-box");
    let pvc = bodies
        .iter()
        .find(|(k, _)| k == "POST /api/v1/namespaces/market-buyer-box/persistentvolumeclaims")
        .expect("a claim was created");
    assert_eq!(pvc.1["metadata"]["name"], claim.as_str());
    assert_eq!(pvc.1["spec"]["storageClassName"], "longhorn");
    assert_eq!(pvc.1["spec"]["resources"]["requests"]["storage"], "5Gi");
    assert_eq!(pvc.1["spec"]["accessModes"][0], "ReadWriteOnce");

    // Fulfilment is once-only: later reconcile passes create nothing more.
    // They do look at the seller's node, whose slot is running.
    let writes = || {
        kube.seen()
            .into_iter()
            .filter(|r| !r.starts_with("GET /api/v1/nodes/"))
            .count()
    };
    let seen = writes();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(writes(), seen);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

/// A restic request through the backup door, with Basic credentials.
async fn door(edge: &Edge, path: &str, creds: Option<(&str, &str)>) -> (u16, String) {
    let mut request = edge.client.get(format!("{}{path}", edge.base));
    if let Some((user, secret)) = creds {
        request = request.basic_auth(user, Some(secret));
    }
    let response = request.send().await.expect("request reaches the registrar");
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

fn sha256_hex(text: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
async fn the_backup_door_opens_with_the_buyers_key_and_starts_a_server() {
    let net = Net::start().await;
    // Answers 404 to the Service lookup until the door has asked for one.
    let kube = KubeStub::expecting_bearer(201, common::KUBE_TOKEN).await;
    let edge = Edge::start_market_and_mesh_tweaked(
        "market-backup-door",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        |opts, _| {
            opts.market.as_mut().expect("market").storage_image =
                Some("losos.local/rest-server:0.14.0".to_string());
        },
    )
    .await;
    let order_id = buy_paid(&edge, &net, "storage", 5).await;
    wait_for_volume(&edge).await;
    let secret = "a secret only the recovery code makes";
    let key = sha256_hex(secret);
    let config = format!("/market/storage/{order_id}/config");

    // No key yet: nobody gets in, whatever they send.
    assert_eq!(door(&edge, &config, None).await.0, 401);
    assert_eq!(door(&edge, &config, Some((&order_id, secret))).await.0, 401);

    // Only the buyer sets the key.
    let set = |id: &str, token: &str| {
        with(
            auth(id, token),
            json!({ "order_id": order_id, "door": key }),
        )
    };
    assert_eq!(
        edge.post("/market/storage-door", set("seller-box", GOOD_TOKEN))
            .await
            .0,
        404
    );
    assert_eq!(
        edge.post("/market/storage-door", set("buyer-box", "wrong"))
            .await
            .0,
        401
    );
    let (status, body) = edge
        .post("/market/storage-door", set("buyer-box", OTHER_TOKEN))
        .await;
    assert_eq!(status, 204, "{body}");

    // A wrong key, the key on another order's path, or a path that is not
    // restic's are refused before anything reaches the cluster.
    // The reconciler asks whether the seller's node is Ready on its own
    // passes (`seller_presence`), which a heartbeat or a tick can start
    // inside this window; that read is not the door's, so it is not counted.
    // The volume pass (`storage::volumes_pass`) probes bought volumes whose
    // door has a key on its own schedule: it may read the order's Service and
    // Deployment between `before` and the check; those reads are not the
    // door's either.
    let reconciler_kube_read = |req: &str| {
        req.starts_with("GET /api/v1/nodes/")
            || (req.starts_with("GET /api/v1/namespaces/") && req.contains("/services/rest-"))
            || (req.starts_with("GET /apis/apps/v1/namespaces/")
                && req.contains("/deployments/rest-"))
    };
    let door_calls = || {
        kube.seen()
            .into_iter()
            .filter(|s| !reconciler_kube_read(s))
            .count()
    };
    let before = door_calls();
    assert_eq!(
        door(&edge, &config, Some((&order_id, "guess"))).await.0,
        401
    );
    assert_eq!(
        door(
            &edge,
            "/market/storage/ord_00/config",
            Some(("ord_00", secret))
        )
        .await
        .0,
        401
    );
    assert_eq!(
        door(
            &edge,
            &format!("/market/storage/{order_id}/admin"),
            Some((&order_id, secret))
        )
        .await
        .0,
        404
    );
    assert_eq!(door_calls(), before, "{:?}", kube.seen());

    // The right key reaches the cluster. The stub's Service has an address
    // nothing answers on, so the door says to come back.
    let (status, body) = door(&edge, &config, Some((&order_id, secret))).await;
    assert_eq!(status, 503, "{body}");
    assert!(kube
        .seen()
        .iter()
        .any(|r| r.starts_with("GET /api/v1/namespaces/market-buyer-box/services/rest-")));
    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_storage_order_is_not_provisioned_until_its_claim_is_bound() {
    let net = Net::start().await;
    let kube = KubeStub::start_with_claim_phase(409, "Pending").await;
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-pending",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    buy_paid(&edge, &net, "storage", 2).await;

    // The reconciler polls the pending claim on its own cadence; wait for two
    // polls instead of sleeping a fixed time the loaded sandbox can outrun.
    wait_until("two claim polls", || {
        kube.seen()
            .iter()
            .filter(|path| path.starts_with("GET ") && path.contains("/persistentvolumeclaims/"))
            .count()
            >= 2
    })
    .await;
    let account = buyer_account(&edge).await;
    assert!(account["purchases"][0]["volume"].is_null());

    kube.set_claim_phase("Bound");
    let account = wait_for_volume(&edge).await;
    assert_eq!(account["purchases"][0]["status"], "paid");
    assert_eq!(account["entitlements"]["storage_gib"], 2);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_lapsed_volume_keeps_its_units_until_its_claim_is_deleted() {
    lapsed_claim_holds_its_units("market-lapsed-volume", "volume", "Bound").await;
}

/// A claim that was created but never bound still asks Longhorn for its GiB
/// and may bind later, so it holds the units just like a bound one.
#[tokio::test]
async fn a_lapsed_claim_that_never_bound_keeps_its_units_too() {
    lapsed_claim_holds_its_units("market-lapsed-unbound", "claim", "Pending").await;
}

/// Seed ten GiB, all sold to an order whose month ran out long ago and whose
/// claim, recorded under `field`, is still in the mesh in `phase`. The units
/// stay off the shelf until the claim is deleted.
async fn lapsed_claim_holds_its_units(tag: &str, field: &str, phase: &str) {
    let net = Net::start().await;
    let kube = KubeStub::start_with_claim_phase(409, phase).await;
    let mut order = json!({
        "id": "ord_old", "listing_id": "lst_old", "buyer": "buyer-box",
        "seller": "seller-box", "kind": "storage", "quantity": 10,
        "unit_price": 100, "amount": 1000, "fee": 40, "currency": "usd",
        "status": "paid", "created_at": 0,
        "paid_at": 0, "expires_at": 1,
    });
    order[field] = json!("market-buyer-box/ord-old");
    let state = json!({
        "sellers": { "seller-box": { "payout": "0x7777777777777777777777777777777777777777" } },
        "listings": { "lst_old": {
            "id": "lst_old", "seller": "seller-box", "kind": "storage",
            "unit_price": 100, "capacity": 10, "active": true, "created_at": 0,
        }},
        "orders": { "ord_old": order },
    });
    let edge = Edge::start_market_with_state(
        tag,
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        &[("seller-box", true)],
        &state,
    )
    .await;

    // The claim is still there, so the GiB are still Longhorn's. Wait for the
    // reconciler's poll instead of sleeping a time the loaded sandbox outruns.
    let want = "GET /api/v1/namespaces/market-buyer-box/persistentvolumeclaims/ord-old";
    wait_until("the claim read", || kube.seen().iter().any(|p| p == want)).await;
    let (_, shelf) = browse(&edge).await;
    assert_eq!(
        shelf,
        json!([]),
        "units of a live {phase} claim were put back on sale"
    );

    // The operator deletes it; the next pass returns the units.
    kube.set_claim_phase("Gone");
    let mut shelf = Value::Null;
    for _ in 0..100 {
        shelf = browse(&edge).await.1;
        if shelf.as_array().is_some_and(|a| !a.is_empty()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(shelf[0]["available"], 10);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_conflict_from_the_apiserver_counts_as_already_provisioned() {
    let net = Net::start().await;
    let kube = KubeStub::start(409).await;
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-conflict",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    buy_paid(&edge, &net, "storage", 2).await;
    let account = wait_for_volume(&edge).await;
    assert_eq!(account["entitlements"]["storage_gib"], 2);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_refused_claim_stays_pending_and_never_loses_the_payment() {
    let net = Net::start().await;
    let kube = KubeStub::start(403).await;
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-refused",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    buy_paid(&edge, &net, "storage", 3).await;

    // The reconciler keeps retrying …
    wait_until("two retries", || kube.seen().len() >= 2).await;
    // … and the buyer still holds the entitlement, with no volume yet.
    let account = buyer_account(&edge).await;
    assert_eq!(account["purchases"][0]["status"], "paid");
    assert!(account["purchases"][0]["volume"].is_null());
    assert_eq!(account["entitlements"]["storage_gib"], 3);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_claim_that_is_not_bound_yet_is_not_reported_as_a_volume() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    kube.set_claim_phase("Pending");
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-pending-201",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    buy_paid(&edge, &net, "storage", 4).await;

    // No storage class, or no capacity: the claim stays Pending, and the
    // reconciler keeps checking instead of recording a volume.
    wait_until("two claim reads", || {
        kube.seen()
            .iter()
            .filter(|s| s.starts_with("GET ") && s.contains("/persistentvolumeclaims/"))
            .count()
            >= 2
    })
    .await;
    let account = buyer_account(&edge).await;
    assert_eq!(account["purchases"][0]["status"], "paid");
    assert!(account["purchases"][0]["volume"].is_null());

    // Once it binds, the next pass records it.
    kube.set_claim_phase("Bound");
    wait_for_volume(&edge).await;

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

/// A restic-shaped stand-in for a volume's `rest-server`: it answers
/// whatever reaches the port, which is all the edge's health probe asks.
async fn rest_stub() -> (String, oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
        .await
        .expect("bind the rest-server stub");
    let (stop, rx) = oneshot::channel::<()>();
    let join = tokio::spawn(async move {
        let app = Router::new().fallback(|| async { axum::http::StatusCode::OK });
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = rx.await;
            })
            .await;
    });
    ("127.0.0.1".to_string(), stop, join)
}

/// Poll `ready` in small steps (up to ~5 s): the reconciler's cadence, not a
/// fixed sleep the loaded sandbox can outrun. Panics, naming `what`, on timeout.
async fn wait_until(what: &str, mut ready: impl FnMut() -> bool) {
    for _ in 0..100 {
        if ready() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("timed out waiting for {what}");
}

/// Wait until the buyer's first purchase reports `volume_ok` as `up`.
async fn wait_for_volume_ok(edge: &Edge, up: bool) -> Value {
    for _ in 0..200 {
        let account = buyer_account(edge).await;
        if account["purchases"][0]["volume_ok"].as_bool() == Some(up) {
            return account;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("volume_ok never became {up}");
}

/// Poll the buyer's account until `purchases[0]` satisfies `when`.
async fn wait_for(edge: &Edge, when: impl Fn(&Value) -> bool, why: &str) -> Value {
    for _ in 0..200 {
        let account = buyer_account(edge).await;
        if when(&account["purchases"][0]) {
            return account;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{why}");
}

#[tokio::test]
async fn the_edge_probes_a_bought_volume_and_refunds_a_silent_one() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    // The stub's Services answer with this address, so the probe reaches the
    // rest-server stand-in below.
    let (ip, stop, join) = rest_stub().await;
    kube.set_cluster_ip(&ip);
    let edge = Edge::start_market_and_mesh_tweaked(
        "market-volume-health",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        |opts, _| {
            let market = opts.market.as_mut().expect("market");
            market.storage_image = Some("losos.local/rest-server:0.14.0".to_string());
            // Refund a volume that has been silent for 2 s, so a test can
            // watch it happen.
            market.offline_refund_secs = 2;
        },
    )
    .await;
    let order_id = buy_paid(&edge, &net, "storage", 5).await;
    wait_for_volume(&edge).await;

    // The buyer opens the door, and from then on the edge checks the volume
    // on its passes until the slot is over.
    let secret = "a secret only the recovery code makes";
    let set = with(
        auth("buyer-box", OTHER_TOKEN),
        json!({ "order_id": order_id, "door": sha256_hex(secret) }),
    );
    assert_eq!(edge.post("/market/storage-door", set).await.0, 204);
    let account = wait_for_volume_ok(&edge, true).await;
    assert_eq!(account["purchases"][0]["volume_ok"], true);
    assert_eq!(account["purchases"][0]["status"], "paid");

    // The volume stops answering. Inside the operator's limit the slot ends
    // and the buyer is made whole, the way an offline box is.
    let _ = stop.send(());
    let account = wait_for_volume_ok(&edge, false).await;
    assert_eq!(account["purchases"][0]["volume_ok"], false);
    // The edge decides the refund, both boxes sign it, and the escrow call
    // goes out: the whole deposit back (`refund`), or a split (`split`).
    let purchase = wait_for(
        &edge,
        |p| {
            p["escrow"]["reason"].as_str() == Some("volumeDown")
                && p["escrow"]["step"]
                    .as_str()
                    .is_some_and(|step| step == "refund" || step == "split")
        },
        "the volume was never refunded",
    )
    .await;
    let purchase = &purchase["purchases"][0];
    if purchase["escrow"]["step"] == "split" {
        let refunded = purchase["escrow"]["refund"].as_u64().expect("a split");
        assert!(
            refunded > 0 && refunded < purchase["amount"].as_u64().unwrap(),
            "split refund amount out of expected bounds"
        );
    }

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
    join.abort();
}

#[tokio::test]
async fn a_lapsed_volume_serves_nothing_and_its_server_is_stopped() {
    let net = Net::start().await;
    let kube = KubeStub::start_with_claim_phase(201, "Bound").await;
    // A month-old order whose claim is still there, with the buyer's door
    // key on record.
    let order = json!({
        "id": "ord_old", "listing_id": "lst_old", "buyer": "buyer-box",
        "seller": "seller-box", "kind": "storage", "quantity": 10,
        "unit_price": 100, "amount": 1000, "fee": 40, "currency": "usd",
        "status": "paid", "created_at": 0,
        "paid_at": 0, "expires_at": 1,
        "volume": "market-buyer-box/ord-old",
    });
    let state = json!({
        "sellers": { "seller-box": { "payout": "0x7777777777777777777777777777777777777777" } },
        "listings": { "lst_old": {
            "id": "lst_old", "seller": "seller-box", "kind": "storage",
            "unit_price": 100, "capacity": 10, "active": true, "created_at": 0,
        }},
        "orders": { "ord_old": order },
        "doors": { "ord_old": {
            "key": sha256_hex("a secret only the recovery code makes"),
            "upstream": "ab".repeat(32),
        }},
    });
    let edge = Edge::start_market_state_tweaked(
        "market-door-expiry",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        &[("seller-box", true)],
        &state,
        |opts, _| {
            opts.market.as_mut().expect("market").storage_image =
                Some("losos.local/rest-server:0.14.0".to_string());
        },
    )
    .await;

    // The pass scales the server to zero and drops the door.
    let patch =
        "PATCH /apis/apps/v1/namespaces/market-buyer-box/deployments/rest-ord-old".to_string();
    let mut seen = false;
    for _ in 0..100 {
        seen = kube.seen().contains(&patch);
        if seen {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(seen, "{:?}", kube.seen());

    // And the door itself is shut for the right key too, however long the
    // buyer's box keeps trying.
    for _ in 0..3 {
        let (status, _) = door(
            &edge,
            "/market/storage/ord_old/config",
            Some(("ord_old", "a secret only the recovery code makes")),
        )
        .await;
        assert_eq!(status, 401);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // A key set on the lapsed order is refused as well.
    let set = with(
        auth("buyer-box", OTHER_TOKEN),
        json!({ "order_id": "ord_old", "door": sha256_hex("another secret") }),
    );
    assert_eq!(edge.post("/market/storage-door", set).await.0, 404);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn compute_orders_are_a_credit_and_touch_no_cluster() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    let edge = Edge::start_with_market_and_mesh(
        "market-fulfil-compute",
        &tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
    )
    .await;
    buy_paid(&edge, &net, "compute", 12).await;

    tokio::time::sleep(Duration::from_millis(300)).await;
    let account = buyer_account(&edge).await;
    assert_eq!(account["entitlements"]["compute_vcpu_hours"], 12);
    assert_eq!(account["entitlements"]["storage_gib"], 0);
    assert!(account["purchases"][0]["volume"].is_null());
    // Only the seller's node is looked at, for the running slot.
    assert!(
        kube.seen()
            .iter()
            .all(|r| r == "GET /api/v1/nodes/seller-box"),
        "{:?}",
        kube.seen()
    );

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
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
    net.shutdown().await;
}

#[tokio::test]
async fn an_edge_without_a_market_sells_no_hardware() {
    let edge = Edge::start("market-hardware-off", &tenants()).await;
    let response = edge
        .client
        .get(format!("{}/market/hardware", edge.base))
        .send()
        .await
        .expect("reaches the registrar");
    assert_eq!(response.status().as_u16(), 503);
    edge.shutdown().await;
}

// ── virtual machines (crate::vms) ───────────────────────────────────────

const VM_DOMAIN: &str = "vms.example.test";

/// Buyer and seller on the market, the seller also cleared for the mesh so
/// it can join and say it hosts machines.
fn vm_tenants() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN)
            .with_market()
            .with_cluster(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ]
}

/// A market edge whose mesh runs machines, published under [`VM_DOMAIN`].
async fn vm_edge(tag: &str, net: &Net, kube: &KubeStub, max_upload: u64) -> Edge {
    Edge::start_market_tweaked(
        tag,
        &vm_tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        move |opts, dir| {
            let market = opts.market.as_mut().expect("the market is on");
            market.vms = Some(losos_registrar::vms::VmOpts {
                catalogue: None,
                shape: losos_registrar::vms::Shape::default(),
                storage_class: Some("losos-vm-local".to_string()),
                upload_dir: dir.path_str("vm-images"),
                max_upload_bytes: max_upload,
                fetch_base: "https://register.example.test".to_string(),
                domain: Some(VM_DOMAIN.to_string()),
            });
        },
    )
    .await
}

/// The seller joins the mesh, hosting machines or not.
async fn join_hosting(edge: &Edge, host_vms: bool) {
    let (status, body) = edge
        .post(
            "/cluster/join",
            json!({
                "appliance_id": "seller-box",
                "token": GOOD_TOKEN,
                "node_name": "seller-box",
                "share_compute": false,
                "host_vms": host_vms,
            }),
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A QCOW2 version 3 header for a disk of `virtual_size` bytes, padded to
/// `len` bytes.
fn qcow2(virtual_size: u64, len: usize) -> Vec<u8> {
    let mut file = vec![0u8; len.max(32)];
    file[..4].copy_from_slice(b"QFI\xfb");
    file[4..8].copy_from_slice(&3u32.to_be_bytes());
    file[24..32].copy_from_slice(&virtual_size.to_be_bytes());
    file
}

async fn put(edge: &Edge, path: &str, body: Vec<u8>) -> (u16, String) {
    let response = edge
        .client
        .put(format!("{}{path}", edge.base))
        .body(body)
        .send()
        .await
        .expect("upload reaches the registrar");
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

async fn wait_for_machines(edge: &Edge) -> Value {
    for _ in 0..100 {
        let account = buyer_account(edge).await;
        if account["purchases"][0]["vm"]["created"] == true {
            return account;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the machines were never created");
}

#[tokio::test]
async fn the_machine_catalogue_is_public_and_needs_machines_on() {
    let net = Net::start().await;
    let plain = Edge::start_with_market("vm-catalogue-off", &tenants(), &net.base).await;
    let response = plain
        .client
        .get(format!("{}/market/vm-images", plain.base))
        .send()
        .await
        .expect("catalogue reaches the registrar");
    assert_eq!(response.status().as_u16(), 503);
    plain.shutdown().await;

    let kube = KubeStub::start(201).await;
    let edge = vm_edge("vm-catalogue", &net, &kube, 1 << 30).await;
    let response = edge
        .client
        .get(format!("{}/market/vm-images", edge.base))
        .send()
        .await
        .expect("catalogue reaches the registrar");
    assert_eq!(response.status().as_u16(), 200);
    let catalogue: Value = response.json().await.expect("JSON");
    assert_eq!(catalogue["fee_bps"], 5000);
    assert_eq!(catalogue["published"], true);
    let losos = catalogue["images"]
        .as_array()
        .expect("images")
        .iter()
        .find(|i| i["id"] == "losos")
        .expect("LosOS is offered");
    assert_eq!(losos["efi"], true);
    assert_eq!(losos["memory_mib"], 4096);
    // The page picks a system, not a mirror: no source URL leaves the edge.
    assert!(!catalogue.to_string().contains("https://"));
    assert!(!catalogue.to_string().contains("docker://"));

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn only_a_box_that_hosts_machines_can_list_them() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    let edge = vm_edge("vm-list-gate", &net, &kube, 1 << 30).await;
    ready_seller(&edge).await;

    join_hosting(&edge, false).await;
    let (status, body) = list(&edge, "vm", 900, 4).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("sharing its storage"), "{body}");

    join_hosting(&edge, true).await;
    let (status, body) = list(&edge, "vm", 900, 4).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = list(&edge, "vm", 900, 51).await;
    assert_eq!(status, 400, "{body}");

    let (_, body) = edge
        .post("/market/account", auth("seller-box", GOOD_TOKEN))
        .await;
    let seller = parse(&body);
    assert_eq!(seller["can_host_vms"], true);
    assert_eq!(seller["vm_fee_bps"], 5000);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_machine_order_is_split_in_half_and_becomes_replicas_on_the_hosting_box() {
    let net = Net::start().await;
    let kube = KubeStub::expecting_bearer(201, common::KUBE_TOKEN).await;
    let edge = vm_edge("vm-order", &net, &kube, 1 << 30).await;
    let seller = ready_seller(&edge).await;
    join_hosting(&edge, true).await;
    let (status, body) = list(&edge, "vm", 900, 4).await;
    assert_eq!(status, 201, "{body}");
    let listing_id = parse(&body)["listing_id"].as_str().expect("id").to_string();

    // A machine order needs an image and a name.
    let (status, _) = order(&edge, &listing_id, 2).await;
    assert_eq!(status, 400);
    let machine = |image: &str| {
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({
                "listing_id": listing_id,
                "quantity": 2,
                "image": image,
                "name": "web",
                "user_data": "#cloud-config\npackages: [nginx]\n",
            }),
        )
    };
    let (status, _) = edge.post("/market/orders", machine("no-such-os")).await;
    assert_eq!(status, 400);
    let (status, body) = edge.post("/market/orders", machine("ubuntu-24.04")).await;
    assert_eq!(status, 201, "{body}");
    let checkout = parse(&body);
    assert_eq!(checkout["amount"], 1800);
    assert_eq!(
        checkout["fee"], 900,
        "half to the platform, half to the host"
    );
    // The invoice the buyer's wallet pays says the same, in USDC.
    assert_eq!(checkout["stablecoin"]["gross"], "18000000");
    assert_eq!(checkout["stablecoin"]["fee"], "9000000");
    let order_id = checkout["order_id"].as_str().expect("order id").to_string();
    pay_order(&edge, &net, &checkout, &seller, 1).await;

    let account = wait_for_machines(&edge).await;
    let vm = &account["purchases"][0]["vm"];
    assert_eq!(vm["image"], "ubuntu-24.04");
    assert_eq!(vm["name"], "web");
    let stem = format!("vm-{}", &order_id["ord_".len().."ord_".len() + 12]);
    assert_eq!(
        vm["address"],
        format!("https://{stem}.{VM_DOMAIN}").as_str()
    );
    assert_eq!(account["entitlements"]["vm_replicas"], 2);

    let bodies = kube.bodies();
    let machines: Vec<&Value> = bodies
        .iter()
        .filter(|(k, _)| {
            k == "POST /apis/kubevirt.io/v1/namespaces/market-buyer-box/virtualmachines"
        })
        .map(|(_, v)| v)
        .collect();
    assert_eq!(machines.len(), 2);
    assert_eq!(
        machines[0]["metadata"]["name"],
        format!("{stem}-0").as_str()
    );
    assert_eq!(
        machines[1]["metadata"]["name"],
        format!("{stem}-1").as_str()
    );
    let spec = &machines[0]["spec"]["template"]["spec"];
    assert_eq!(spec["nodeSelector"]["losos.dev/appliance"], "seller-box");
    assert_eq!(spec["tolerations"][0]["key"], "losos.dev/compute-window");
    let disk = &machines[0]["spec"]["dataVolumeTemplates"][0]["spec"];
    assert!(disk["source"]["http"]["url"]
        .as_str()
        .expect("an http source")
        .starts_with("https://cloud-images.ubuntu.com/"));
    assert_eq!(disk["storage"]["storageClassName"], "losos-vm-local");
    assert!(machines[0].to_string().contains("packages: [nginx]"));
    assert!(bodies
        .iter()
        .any(|(k, _)| k == "POST /api/v1/namespaces/market-buyer-box/services"));

    // Traefik is pointed at the Service.
    let host = format!("Host(`{stem}.{VM_DOMAIN}`)");
    assert!(
        edge.wait_for(|| edge.traefik_yaml().is_some_and(|d| d.contains(&host)))
            .await
    );
    let routes = edge.traefik_yaml().expect("the machine's route");
    assert!(
        routes.contains(&format!("Host(`{stem}.{VM_DOMAIN}`)")),
        "{routes}"
    );
    assert!(routes.contains(&format!("http://{}:80", common::STUB_CLUSTER_IP)));

    // The buyer sees each replica; the seller and strangers see none.
    let (status, body) = edge
        .post("/market/vms/status", auth("buyer-box", OTHER_TOKEN))
        .await;
    assert_eq!(status, 200, "{body}");
    let status_view = parse(&body);
    assert_eq!(status_view[0]["order_id"], order_id.as_str());
    assert_eq!(status_view[0]["replicas"][0]["status"], "Running");
    assert_eq!(status_view[0]["replicas"][1]["status"], "Running");
    let (status, body) = edge
        .post("/market/vms/status", auth("seller-box", GOOD_TOKEN))
        .await;
    assert_eq!(status, 200);
    assert_eq!(parse(&body), json!([]));

    // Created once.
    let seen = kube
        .seen()
        .iter()
        .filter(|s| s.starts_with("POST "))
        .count();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        kube.seen()
            .iter()
            .filter(|s| s.starts_with("POST "))
            .count(),
        seen
    );

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn an_uploaded_qcow2_is_kept_and_only_its_token_fetches_it() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    let edge = vm_edge("vm-upload", &net, &kube, 64 * 1024).await;

    let ticket = |name: &str| {
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({ "name": name, "efi": true }),
        )
    };
    let (status, _) = edge
        .post(
            "/market/vm-images/ticket",
            with(auth("buyer-box", "wrong"), json!({ "name": "x" })),
        )
        .await;
    assert_eq!(status, 401);

    // Not a QCOW2.
    let (status, body) = edge.post("/market/vm-images/ticket", ticket("junk")).await;
    assert_eq!(status, 201, "{body}");
    let path = parse(&body)["upload_path"]
        .as_str()
        .expect("path")
        .to_string();
    let (status, _) = put(&edge, &path, b"<html>not a disk</html>".repeat(4)).await;
    assert_eq!(status, 415);
    // Too large.
    let (status, _) = put(&edge, &path, qcow2(1 << 30, 128 * 1024)).await;
    assert_eq!(status, 413);
    assert!(
        std::fs::read_dir(edge.dir.join("vm-images"))
            .expect("upload dir")
            .next()
            .is_none(),
        "refused uploads leave no file"
    );

    // A good one, with a 3 GiB virtual disk.
    let (status, body) = edge.post("/market/vm-images/ticket", ticket("mine")).await;
    assert_eq!(status, 201, "{body}");
    let ticket_view = parse(&body);
    let upload_id = ticket_view["upload_id"].as_str().expect("id").to_string();
    let path = ticket_view["upload_path"]
        .as_str()
        .expect("path")
        .to_string();
    let file = qcow2(3 << 30, 40 * 1024);
    let (status, body) = put(&edge, &path, file.clone()).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(parse(&body)["min_disk_gib"], 3);
    // The ticket is spent.
    let (status, _) = put(&edge, &path, file.clone()).await;
    assert_eq!(status, 404);

    let (_, body) = edge
        .post("/market/account", auth("buyer-box", OTHER_TOKEN))
        .await;
    let account = parse(&body);
    let mine = account["uploads"]
        .as_array()
        .expect("uploads")
        .iter()
        .find(|u| u["id"] == upload_id.as_str())
        .expect("the stored upload is listed");
    assert_eq!(mine["stored"], true);
    assert_eq!(mine["name"], "mine");
    assert!(!body.contains(path.trim_start_matches("/market/vm-images/upload/")));

    // The fetch token is only in the store; read it there, as CDI would be
    // told it through the DataVolume. The harness key is a test key, so the
    // store is the test ledger.
    let store: Value = serde_json::from_str(
        &std::fs::read_to_string(edge.dir.join("market-test.json")).expect("market-test.json"),
    )
    .expect("store is JSON");
    let token = store["uploads"][&upload_id]["token"]
        .as_str()
        .expect("token")
        .to_string();
    assert!(!body.contains(&token), "the owner's view carries no token");
    let fetched = edge
        .client
        .get(format!("{}/market/vm-images/fetch/{token}", edge.base))
        .send()
        .await
        .expect("fetch");
    assert_eq!(fetched.status().as_u16(), 200);
    assert_eq!(fetched.bytes().await.expect("bytes").as_ref(), &file[..]);
    let ranged = edge
        .client
        .get(format!("{}/market/vm-images/fetch/{token}", edge.base))
        .header("range", "bytes=24-31")
        .send()
        .await
        .expect("ranged fetch");
    assert_eq!(ranged.status().as_u16(), 206);
    assert_eq!(
        ranged.bytes().await.expect("bytes").as_ref(),
        &(3u64 << 30).to_be_bytes()
    );
    let wrong = "0".repeat(64);
    let response = edge
        .client
        .get(format!("{}/market/vm-images/fetch/{wrong}", edge.base))
        .send()
        .await
        .expect("fetch");
    assert_eq!(response.status().as_u16(), 404);

    // Another tenant cannot remove it; the owner can, and the file goes.
    let (status, _) = edge
        .post(
            "/market/vm-images/remove",
            with(
                auth("seller-box", GOOD_TOKEN),
                json!({ "upload_id": upload_id }),
            ),
        )
        .await;
    assert_eq!(status, 404);
    let (status, _) = edge
        .post(
            "/market/vm-images/remove",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "upload_id": upload_id }),
            ),
        )
        .await;
    assert_eq!(status, 204);
    assert!(!edge
        .dir
        .join(&format!("vm-images/{upload_id}.qcow2"))
        .exists());

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_replica_of_an_upload_imports_it_from_the_edge() {
    let net = Net::start().await;
    let kube = KubeStub::start(201).await;
    let edge = vm_edge("vm-upload-order", &net, &kube, 64 * 1024).await;
    let seller = ready_seller(&edge).await;
    join_hosting(&edge, true).await;
    let (_, body) = list(&edge, "vm", 500, 2).await;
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
    assert_eq!(put(&edge, &path, qcow2(30 << 30, 4096)).await.0, 201);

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
    pay_order(&edge, &net, &checkout, &seller, 1).await;
    wait_for_machines(&edge).await;

    let bodies = kube.bodies();
    let machine = bodies
        .iter()
        .find(|(k, _)| k.ends_with("/virtualmachines"))
        .map(|(_, v)| v)
        .expect("a machine");
    let disk = &machine["spec"]["dataVolumeTemplates"][0]["spec"];
    let url = disk["source"]["http"]["url"].as_str().expect("http source");
    assert!(url.starts_with("https://register.example.test/market/vm-images/fetch/"));
    // The disk is at least the image's virtual size.
    assert_eq!(disk["storage"]["resources"]["requests"]["storage"], "30Gi");
    assert_eq!(
        machine["spec"]["template"]["spec"]["domain"]["firmware"]["bootloader"]["efi"]
            ["secureBoot"],
        false
    );

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}

#[tokio::test]
async fn a_lapsed_machine_order_is_halted_and_keeps_its_disks() {
    let net = Net::start().await;
    let kube = KubeStub::start(200).await;
    let order_id = "ord_aaaabbbbccccddddeeeeffff";
    let paid = now() - 40 * 24 * 3600;
    let state = json!({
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
                "service_ip": "10.43.7.9",
            },
        }},
    });
    let edge = Edge::start_market_tweaked(
        "vm-lapse",
        &vm_tenants(),
        &net.base,
        MeshFixture::enabled(&kube.base),
        move |opts, dir| {
            // The harness key is a test key: seed the test ledger.
            std::fs::write(
                dir.join("market-test.json"),
                serde_json::to_vec(&state).expect("serialize"),
            )
            .expect("seed market-test.json");
            let market = opts.market.as_mut().expect("the market is on");
            market.vms = Some(losos_registrar::vms::VmOpts {
                catalogue: None,
                shape: losos_registrar::vms::Shape::default(),
                storage_class: None,
                upload_dir: dir.path_str("vm-images"),
                max_upload_bytes: 1 << 20,
                fetch_base: "https://register.example.test".to_string(),
                domain: Some(VM_DOMAIN.to_string()),
            });
        },
    )
    .await;

    let stem = "vm-aaaabbbbcccc";
    assert!(
        edge.wait_for(|| kube
            .seen()
            .iter()
            .filter(|s| s.starts_with("PATCH "))
            .count()
            == 2)
            .await,
        "{:?}",
        kube.seen()
    );
    let bodies = kube.bodies();
    let patch = bodies
        .iter()
        .find(|(k, _)| {
            k == &format!(
                "PATCH /apis/kubevirt.io/v1/namespaces/market-buyer-box/virtualmachines/{stem}-0"
            )
        })
        .expect("the first replica was patched");
    assert_eq!(patch.1, json!({ "spec": { "runStrategy": "Halted" } }));
    assert!(
        !kube.seen().iter().any(|s| s.starts_with("DELETE ")),
        "nothing is deleted"
    );
    // A halted machine is not published.
    assert!(
        edge.wait_for(|| edge.traefik_yaml().is_none()).await,
        "{:?}",
        edge.traefik_yaml()
    );
    let account = buyer_account(&edge).await;
    assert_eq!(account["purchases"][0]["vm"]["halted"], true);
    assert_eq!(account["entitlements"]["vm_replicas"], 0);

    edge.shutdown().await;
    kube.shutdown().await;
    net.shutdown().await;
}
