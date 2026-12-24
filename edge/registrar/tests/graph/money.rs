//! What moves money, both ways: payout addresses, escrow keys, coin keys,
//! fees, chain calls and the euro ramp.

use losos_registrar::stablecoin::payout_message;
use losos_registrar::stablecoin::BASE_SEPOLIA;
use serde_json::{json, Value};

use crate::common::chain::start_chain;
use crate::common::escrow::{personal_sign, wallet};
use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

async fn start(tag: &str) -> Edge {
    let boxes = [
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN).with_market(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ];
    let (_, url) = start_chain().await;
    Edge::start_with_market(tag, &boxes, &url).await
}

#[tokio::test]
async fn a_box_sets_where_it_is_paid() {
    let edge = start("graph-payout").await;
    let seller = Twin::new(&edge, "seller-box", GOOD_TOKEN);
    let (key, address) = wallet(1);
    let signature = personal_sign(&key, &payout_message(BASE_SEPOLIA, &address));
    let set = json!({ "address": address, "signature": signature });
    assert_eq!(seller.same("/market/payout", set).await.0, 204);
    let forged = json!({ "address": wallet(2).1, "signature": signature });
    assert!(seller.same("/market/payout", forged).await.0 >= 400);
    let (_, account) = seller.same("/market/account", json!({})).await;
    assert_eq!(account["payout"], json!(address), "{account}");
    // Nothing is sold yet, so there is nothing to release.
    assert_eq!(seller.same("/market/sales/release", json!({})).await.0, 409);
    let keys = json!({ "evm": wallet(201).1 });
    let decisions = seller.same("/market/escrow/decisions", keys).await;
    assert_eq!(decisions, (200, json!([])));
    edge.shutdown().await;
}

#[tokio::test]
async fn a_chain_call_answers_its_json_rpc_object() {
    let edge = start("graph-rpc").await;
    let buyer = Twin::new(&edge, "buyer-box", OTHER_TOKEN);
    for id in [json!(7), json!("seven"), Value::Null] {
        let call = json!({ "method": "eth_blockNumber", "params": [], "id": id });
        let (status, said) = buyer.same("/market/rpc", call).await;
        assert_eq!((status, &said["result"]), (200, &json!("0x64")), "{said}");
    }
    let refused = json!({ "method": "eth_accounts", "params": [], "id": 1 });
    assert!(buyer.same("/market/rpc", refused).await.0 >= 400);
    edge.shutdown().await;
}

#[tokio::test]
async fn what_the_edge_refuses_is_refused_in_the_same_words() {
    let edge = start("graph-refusals").await;
    let buyer = Twin::new(&edge, "buyer-box", OTHER_TOKEN);
    let calls = [
        ("/market/confirm", json!({ "order_id": "x", "tx": "0x0" })),
        (
            "/market/coins/pay",
            json!({ "order_id": "x", "coin": "btc" }),
        ),
        ("/market/coins/key", json!({ "coin": "btc", "key": "x" })),
        ("/market/fees/pay", json!({ "tx": "0x0" })),
        (
            "/market/storage-door",
            json!({ "order_id": "x", "door": "0" }),
        ),
        ("/market/onramp", json!({ "address": "0x0", "euros": "20" })),
        ("/market/onramp/status", json!({ "order_id": "x" })),
        (
            "/market/escrow/sign",
            json!({ "network": "base-sepolia", "deposit": 1, "refund": 0, "signature": "0x0" }),
        ),
    ];
    for (path, input) in calls {
        let (status, words) = buyer.same(path, input).await;
        assert!(status >= 400, "{path}: {status} {words}");
    }
    edge.shutdown().await;
}
