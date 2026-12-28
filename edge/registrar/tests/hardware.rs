//! Integration tests for hardware orders paid in USDC.
//!
//! The real routes run on a real socket against the chain stand-in. What is
//! asserted: the edge prices the cart from its catalogue, refuses an address
//! it cannot ship to, and counts an order paid only for a confirmed USDC
//! transfer of at least the order's amount from the wallet the order named
//! to the treasury, once.

pub mod common;

use common::chain::{hex, keccak, start_chain, word_u, TREASURY};
use common::escrow::{auth, with};
use common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use losos_registrar::stablecoin::USDC_BASE_SEPOLIA;
use serde_json::{json, Value};

/// The buyer's wallet, the one the order names.
const WALLET: &str = "0x7777777777777777777777777777777777777777";

fn tenants() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN).with_market(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ]
}

fn parse(body: &str) -> Value {
    serde_json::from_str(body).unwrap_or_else(|_| panic!("not JSON: {body}"))
}

fn tx(n: u8) -> String {
    format!("0x{}", hex(&[n; 32]))
}

fn ship(country: &str) -> Value {
    json!({ "name": "Jana Novak", "street": "Hlavna 1", "city": "Bratislava", "postal": "81101", "country": country })
}

/// A mined USDC transfer of `value` base units from `from` to `to`.
fn transfer(from: &str, to: &str, value: u128, block: u64) -> Value {
    let word = |a: &str| format!("0x000000000000000000000000{}", &a[2..]);
    json!({
        "status": "0x1",
        "blockNumber": format!("0x{block:x}"),
        "logs": [{
            "address": USDC_BASE_SEPOLIA,
            "topics": [
                format!("0x{}", hex(&keccak(b"Transfer(address,address,uint256)"))),
                word(from),
                word(to),
            ],
            "data": format!("0x{}", word_u(value)),
        }],
    })
}

async fn order(edge: &Edge, body: Value) -> (u16, String) {
    edge.post(
        "/market/hardware/orders",
        with(auth("buyer-box", OTHER_TOKEN), body),
    )
    .await
}

async fn pay(edge: &Edge, order_id: &str, tx: &str, who: (&str, &str)) -> (u16, String) {
    let body = json!({ "order_id": order_id, "tx": tx, "network": "base-sepolia" });
    edge.post("/market/hardware/pay", with(auth(who.0, who.1), body))
        .await
}

#[tokio::test]
async fn a_hardware_order_is_priced_by_the_edge_and_paid_by_one_usdc_transfer() {
    let (chain, url) = start_chain().await;
    let edge =
        Edge::start_market_full("hardware-usdc", &tenants(), &url, &[], None, |_, _| {}).await;
    let cart = json!([{ "sku": "box", "quantity": 2 }, { "sku": "gateway", "quantity": 1 }]);

    let (status, body) = order(
        &edge,
        json!({ "items": cart, "ship": ship("US"), "from": WALLET }),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert!(body.contains("does not ship"), "{body}");
    let (status, body) = order(
        &edge,
        json!({ "items": cart, "ship": ship("SK"), "from": "nope" }),
    )
    .await;
    assert_eq!(status, 400, "{body}");

    let (status, body) = order(
        &edge,
        json!({ "items": cart, "ship": ship("SK"), "from": WALLET }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let invoice = parse(&body);
    // 2 x 449.00 + 399.00, from the catalogue: the request names no price.
    assert_eq!(invoice["amount"], 129_700);
    assert_eq!(invoice["currency"], "usd");
    assert_eq!(invoice["chains"][0]["treasury"], TREASURY);
    let order_id = invoice["order_id"].as_str().unwrap().to_string();

    chain.set(|c| {
        c.set_head(101);
        // Short by a cent, from someone else, and the real one.
        c.receipts_mut()
            .insert(tx(1), transfer(WALLET, TREASURY, 1_296_990_000, 100));
        c.receipts_mut()
            .insert(tx(2), transfer(TREASURY, TREASURY, 1_297_000_000, 100));
        c.receipts_mut()
            .insert(tx(3), transfer(WALLET, TREASURY, 1_297_000_000, 100));
    });
    let (status, body) = pay(&edge, &order_id, &tx(1), ("buyer-box", OTHER_TOKEN)).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("less than the order"), "{body}");
    assert_eq!(
        pay(&edge, &order_id, &tx(2), ("buyer-box", OTHER_TOKEN))
            .await
            .0,
        409
    );
    // Another box cannot pay or see someone else's order.
    assert_eq!(
        pay(&edge, &order_id, &tx(3), ("seller-box", GOOD_TOKEN))
            .await
            .0,
        404
    );

    let (status, body) = pay(&edge, &order_id, &tx(3), ("buyer-box", OTHER_TOKEN)).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(parse(&body), json!({ "order_id": order_id, "paid": true }));
    // Asked again, it is still paid; the same transfer pays nothing else.
    assert_eq!(
        pay(&edge, &order_id, &tx(3), ("buyer-box", OTHER_TOKEN))
            .await
            .0,
        200
    );
    let (_, body) = order(
        &edge,
        json!({ "items": [{ "sku": "box", "quantity": 1 }], "ship": ship("DE"), "from": WALLET }),
    )
    .await;
    let second = parse(&body)["order_id"].as_str().unwrap().to_string();
    let (status, body) = pay(&edge, &second, &tx(3), ("buyer-box", OTHER_TOKEN)).await;
    assert_eq!(status, 409, "{body}");
    edge.shutdown().await;
}
