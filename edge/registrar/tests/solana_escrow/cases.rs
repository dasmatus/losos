//! The escrow's cases on one validator, in the order they run: which
//! program counts, which deposits do not, a payment held and released,
//! and an offline seller's slot split.

use serde_json::{json, Value};

use super::common::{Edge, Mesh, GOOD_TOKEN, OTHER_TOKEN};
use super::{
    auth, check_final, confirm, initialize, mesh, order, parse, pay, pay_into, purchase,
    register_boxes, rpc, set_payout, start, validator, with, Wallet, CLONE, PROGRAM, RELEASER_KEY,
};
use losos_registrar::evm_tx::Releaser;
use losos_registrar::solana::base58_encode;
use losos_registrar::solana_escrow::SolanaReleaser;

/// What every case shares: the validator, its genesis and the wallets.
#[derive(losos_fields::Fields)]
#[fields(get(url, buyer, seller, treasury, swarm))]
pub(super) struct World<'a> {
    url: String,
    genesis: String,
    treasury_address: String,
    buyer: &'a Wallet,
    seller: &'a Wallet,
    treasury: &'a Wallet,
    swarm: &'static Mesh,
}

impl World<'_> {
    pub(super) async fn start(&self, tag: &str, state: Option<&Value>, swarm: &Mesh) -> Edge {
        start(
            tag,
            &self.url,
            &self.genesis,
            &self.treasury_address,
            state,
            swarm,
        )
        .await
    }

    pub(super) async fn pay(&self, invoice: &Value, seller: &[u8; 32], nonce: u8) -> String {
        pay(
            &self.url,
            self.buyer,
            &self.treasury.key(),
            invoice,
            seller,
            nonce,
        )
        .await
        .expect("pay")
    }

    pub(super) async fn lamports(&self, who: [u8; 32]) -> u64 {
        let params = json!([base58_encode(&who), { "commitment": "confirmed" }]);
        rpc(&self.url, "getBalance", params).await["value"]
            .as_u64()
            .unwrap()
    }
}

/// A live edge takes only a program nobody can change: the genesis one has
/// no authority anyone can sign for, the copy still has one.
async fn only_a_final_program(world: &World<'_>) {
    check_final(&world.url, PROGRAM).await.expect("final");
    let upgradeable = check_final(&world.url, CLONE)
        .await
        .expect_err("upgradeable");
    assert!(
        upgradeable.to_string().contains("upgraded"),
        "{upgradeable}"
    );
    assert!(check_final(&world.url, &world.treasury.address())
        .await
        .is_err());
}

/// Until the treasury makes its config, the program takes no deposit, and
/// an order needs both boxes' escrow keys first. The edge and the invoice.
async fn no_deposit_without_config(world: &World<'_>, releaser: &[u8; 32]) -> (Edge, Value) {
    let edge = world.start("sol-escrow", None, world.swarm).await;
    set_payout(&edge, world.seller).await;
    let listing = json!({ "kind": "storage", "unit_price": 5, "capacity": 100 });
    let (status, body) = edge
        .post(
            "/market/listings",
            with(auth("seller-box", GOOD_TOKEN), listing),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let listing = parse(&body)["listing_id"].as_str().unwrap().to_string();
    let wanted = json!({ "listing_id": listing, "quantity": 40 });
    let (status, body) = edge
        .post(
            "/market/orders",
            with(auth("buyer-box", OTHER_TOKEN), wanted),
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("escrow key"), "{body}");
    register_boxes(&edge).await;
    let invoice = order(&edge, 40).await;
    let refused = pay(
        &world.url,
        world.buyer,
        &world.treasury.key(),
        &invoice,
        &world.seller.key(),
        1,
    )
    .await;
    assert!(refused.is_err(), "a deposit with no config");
    initialize(PROGRAM, &world.url, world.treasury, releaser).await;
    initialize(CLONE, &world.url, world.treasury, releaser).await;
    (edge, invoice)
}

/// A deposit to the buyer's own address, for another order, naming other
/// box keys, or in a copy of the program does not count.
async fn deposits_that_do_not_count(world: &World<'_>, edge: &Edge, invoice: &Value) {
    let order_id = invoice["order_id"].as_str().unwrap();
    let wrong_seller = world.pay(invoice, &world.buyer.key(), 2).await;
    assert_eq!(confirm(edge, order_id, &wrong_seller).await.0, 409);
    let mut other = invoice.clone();
    other["order_id_hash"] = json!(format!("0x{}", "ab".repeat(32)));
    let wrong_order = world.pay(&other, &world.seller.key(), 3).await;
    assert_eq!(confirm(edge, order_id, &wrong_order).await.0, 409);
    // Other box keys would let the edge move it with a key of its own.
    let mut swapped = invoice.clone();
    swapped["chains"][0]["buyer_box"] = invoice["chains"][0]["seller_box"].clone();
    swapped["chains"][0]["seller_box"] = invoice["chains"][0]["buyer_box"].clone();
    let wrong_boxes = world.pay(&swapped, &world.seller.key(), 7).await;
    assert_eq!(confirm(edge, order_id, &wrong_boxes).await.0, 409);
    let forged = pay_into(
        CLONE,
        &world.url,
        world.buyer,
        &world.treasury.key(),
        invoice,
        &world.seller.key(),
        3,
    )
    .await
    .expect("pay");
    assert_eq!(confirm(edge, order_id, &forged).await.0, 409);
    assert_eq!(purchase(edge, order_id).await["status"], "pending");
}

/// One validator for every case: it takes seconds to start, and the cases
/// use their own orders and nonces.
#[tokio::test(flavor = "multi_thread")]
async fn usdc_on_solana_is_held_in_the_escrow_program() {
    let buyer = Wallet::new(5);
    let seller = Wallet::new(7);
    let treasury = Wallet::new(9);
    let releaser = SolanaReleaser::from_releaser(&Releaser::from_hex(RELEASER_KEY).expect("key"));
    let funded = [buyer.key(), treasury.key(), releaser.address()];
    let Some(chain) = validator(&funded, &buyer.key()).await else {
        return;
    };
    let genesis = rpc(&chain.url, "getGenesisHash", json!([])).await;
    let world = World {
        url: chain.url.clone(),
        genesis: genesis.as_str().expect("genesis").to_string(),
        treasury_address: treasury.address(),
        buyer: &buyer,
        seller: &seller,
        treasury: &treasury,
        swarm: mesh().await,
    };
    only_a_final_program(&world).await;
    let (edge, invoice) = no_deposit_without_config(&world, &releaser.address()).await;
    deposits_that_do_not_count(&world, &edge, &invoice).await;
    let deposit = super::payout::held_and_refunded_twice(&world, &edge, &invoice).await;
    super::payout::released_when_the_slot_is_over(&world, edge, &invoice, &deposit).await;
    super::offline::offline_seller_split(&world).await;
}
