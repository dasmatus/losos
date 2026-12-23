//! One Zcash order from the seller's key to paid: a fresh address of the
//! seller's own, a payment only one server shows, part of it, all of it,
//! mined and confirmed, and the next address paid before it was an order's.

use std::sync::{Arc, Mutex};

use orchard::keys::{FullViewingKey, IncomingViewingKey, Scope, SpendingKey};
use serde_json::json;
use zcash_protocol::consensus::NetworkType;

use super::common::coins::{auth, order, parse, pay, prices};
use super::common::{Edge, GOOD_TOKEN, OTHER_TOKEN};
use super::{
    mine, paid_before_it_was_an_order, payment, receiver, serve, set_key, start_edge, txid_shown,
    ufvk, Chain, Shared,
};

/// A spending key, a seed and a key for another network are refused by
/// name; the seller's own key is taken, and a buyer orders. The listing
/// and the order.
async fn seller_and_order(edge: &Edge, fvk: &FullViewingKey, seller_key: &str) -> (String, String) {
    for (secret, says) in [
        (
            "secret-orchard-sk-regtest1notarealkeyonlyitsshape".to_string(),
            "spending key",
        ),
        (["zoo"; 24].join(" "), "seed phrase"),
        (ufvk(fvk, NetworkType::Main), "another network"),
    ] {
        let (status, body) = set_key(edge, &secret).await;
        assert_eq!(status, 400, "{body}");
        assert!(body.contains(says), "{body}");
    }
    let (status, body) = set_key(edge, seller_key).await;
    assert_eq!(status, 204, "{body}");
    let listing = json!({"kind": "storage", "unit_price": 5, "capacity": 300});
    let (status, body) = edge
        .post("/market/listings", auth("seller-box", GOOD_TOKEN, listing))
        .await;
    assert_eq!(status, 201, "{body}");
    let listing = parse(&body)["listing_id"].as_str().unwrap().to_string();
    let checkout = order(edge, &listing).await;
    assert_eq!(
        checkout["stablecoin"]["coins"],
        json!(["zec"]),
        "{checkout}"
    );
    let order_id = checkout["order_id"].as_str().unwrap().to_string();
    (listing, order_id)
}

/// $5.00 at $40 is 0.125 ZEC, three blocks for an order this size, to an
/// address of the seller's own at an index far above a wallet's.
async fn quoted_address(edge: &Edge, order_id: &str, wallet: &IncomingViewingKey) -> String {
    let invoice = pay(edge, order_id, "zec").await;
    assert_eq!(invoice["amount"], "0.12500000", "{invoice}");
    assert_eq!(invoice["state"], "waiting");
    assert_eq!(invoice["required"], 3);
    let address = invoice["address"].as_str().unwrap().to_string();
    assert!(address.starts_with("uregtest1"), "{address}");
    let uri = invoice["uri"].as_str().unwrap();
    assert!(uri.starts_with(&format!("zcash:{address}?amount=0.125&label=")));
    let to = receiver(&address);
    let index = wallet.diversifier_index(&to).expect("the seller's address");
    assert_eq!(index.as_bytes()[10], 1);
    assert_ne!(to, wallet.address_at(0u32));
    assert_eq!(pay(edge, order_id, "zec").await["address"], address);
    address
}

/// What only the liar shows does not count; part of it is underpaid, the
/// rest in the mempool is seen.
async fn seen_in_the_mempool(
    edge: &Edge,
    order_id: &str,
    honest: &Shared,
    lying: &Shared,
    address: &str,
) {
    let to = receiver(address);
    {
        let mut liar = lying.lock().unwrap();
        liar.mempool.push(payment(1, to, 12_500_000, true));
        liar.mine_pool();
        liar.mempool.push(payment(2, to, 12_500_000, true));
    }
    assert_eq!(pay(edge, order_id, "zec").await["state"], "waiting");
    // Part of it reaches the address as an Ironwood note.
    honest
        .lock()
        .unwrap()
        .mempool
        .push(payment(3, to, 5_000_000, true));
    let short = pay(edge, order_id, "zec").await;
    assert_eq!(short["state"], "underpaid", "{short}");
    assert_eq!(short["paid"], "0.05000000");
    // The rest as an Orchard note.
    honest
        .lock()
        .unwrap()
        .mempool
        .push(payment(4, to, 7_500_000, false));
    let seen = pay(edge, order_id, "zec").await;
    assert_eq!(seen["state"], "seen", "{seen}");
    assert_eq!(seen["paid"], "0.12500000");
    let mut txs: Vec<String> = seen["txs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap().to_string())
        .collect();
    txs.sort();
    let mut want = vec![txid_shown(3), txid_shown(4)];
    want.sort();
    assert_eq!(txs, want);
}

/// Mined, then two blocks on top: paid, and the seller owes the 4% apart.
/// The wallet's first address is shown back, the key never.
async fn mined_and_paid(
    edge: &Edge,
    order_id: &str,
    honest: &Shared,
    lying: &Shared,
    seller_key: &str,
    wallet: &IncomingViewingKey,
) {
    {
        let mut chain = honest.lock().unwrap();
        chain.mine_pool();
        assert_eq!(
            chain.mempool,
            [] as [losos_registrar::zcash::proto::CompactTx; 0]
        );
    }
    lying.lock().unwrap().mine(Vec::new());
    let confirming = pay(edge, order_id, "zec").await;
    assert_eq!(confirming["state"], "confirming", "{confirming}");
    assert_eq!(confirming["confirmations"], 1);
    mine(honest, lying, 2);
    let paid = pay(edge, order_id, "zec").await;
    assert_eq!(paid["state"], "paid", "{paid}");
    let (_, body) = edge
        .post("/market/account", auth("buyer-box", OTHER_TOKEN, json!({})))
        .await;
    assert_eq!(parse(&body)["purchases"][0]["status"], "paid");
    let (_, body) = edge
        .post("/market/account", auth("seller-box", GOOD_TOKEN, json!({})))
        .await;
    let seller_view = parse(&body);
    assert_eq!(seller_view["coin_fees_owed"], 20, "{seller_view}");
    let shown = seller_view["coin_keys"]["zec"].as_str().unwrap();
    assert_eq!(receiver(shown), wallet.address_at(0u32));
    assert!(!body.contains(seller_key));
    assert!(!body.contains("uivk"), "{body}");
}

#[tokio::test]
async fn a_zcash_order_is_paid_to_a_fresh_shielded_address_two_servers_agree_on() {
    // The seller's wallet, made up here; nobody holds it.
    let sk = Option::<SpendingKey>::from(SpendingKey::from_bytes([0x42; 32])).expect("a key");
    let fvk = FullViewingKey::from(&sk);
    let seller_key = ufvk(&fvk, NetworkType::Regtest);
    let wallet = fvk.to_ivk(Scope::External);
    let honest = Arc::new(Mutex::new(Chain::new(100)));
    let lying = Arc::new(Mutex::new(Chain::new(100)));
    let elsewhere = Arc::new(Mutex::new(Chain::new(100)));
    let servers = vec![
        serve("regtest", Arc::clone(&honest)).await,
        serve("regtest", Arc::clone(&honest)).await,
        serve("regtest", Arc::clone(&lying)).await,
        serve("main", Arc::clone(&elsewhere)).await,
    ];
    let edge = start_edge(servers, prices("40.00").await).await;
    let (listing, order_id) = seller_and_order(&edge, &fvk, &seller_key).await;
    let address = quoted_address(&edge, &order_id, &wallet).await;
    seen_in_the_mempool(&edge, &order_id, &honest, &lying, &address).await;
    mined_and_paid(&edge, &order_id, &honest, &lying, &seller_key, &wallet).await;
    paid_before_it_was_an_order(&edge, &listing, &address, &seller_key, &honest, &lying).await;
    edge.shutdown().await;
}
