//! AI models on lent memory, both ways: the catalogue, a quote, the wallet
//! that opens it and what the buyer then sees.

use axum::{routing::get, Router};
use losos_registrar::evm_tx::{balances_data, taps_data, withdrawals_data};
use losos_registrar::inference::InferenceOpts;
use losos_registrar::stablecoin::{address_bytes, tap_key};
use serde_json::{json, Value};

use crate::common::chain::{hex, start_chain, word_u, Chain};
use crate::common::escrow::{set_payout, wallet};
use crate::common::{Edge, TempDir, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

/// A model whose head already answers, on the seller's memory.
fn lay_out(dir: &TempDir) -> InferenceOpts {
    let models = json!([{
        "id": "small", "name": "Small", "file": "small.gguf", "needMiB": 1024,
        "context": 4096, "priceIn": 100_000, "priceOut": 200_000, "licence": "MIT",
    }]);
    std::fs::write(dir.join("models.json"), models.to_string()).expect("the catalogue");
    let now = losos_registrar::market::now_secs();
    let groups = json!({ "groups": { "aa": {
        "id": "aa", "model": "small", "family": "evm", "state": "ready",
        "members": [{ "tenant": "seller-box", "mib": 2048, "port": 42001 }],
        "created_at": now, "started_at": now,
    }}});
    std::fs::write(dir.join("inference.json"), groups.to_string()).expect("the group");
    let head = tokio::net::UnixListener::bind(dir.join("aa.sock")).expect("the head's socket");
    let app = Router::new().route("/health", get(|| async { "ok" }));
    tokio::spawn(async move { axum::serve(head, app).await });
    InferenceOpts::build()
        .models_file(dir.path_str("models.json"))
        .port_range((42000, 52000))
        .env_dir(dir.path_str(""))
        .socket_dir(dir.path_str(""))
        .done()
}

async fn start(tag: &str) -> (Edge, Chain) {
    let boxes = [
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN).with_market(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ];
    let (chain, url) = start_chain().await;
    let edge = Edge::start_market_custom(tag, &boxes, &url, |opts, dir| {
        opts.set_inference(Some(lay_out(dir)));
    })
    .await;
    for (id, name, token) in [
        ("seller-box", "seller.example", GOOD_TOKEN),
        ("buyer-box", "buyer.example", OTHER_TOKEN),
    ] {
        assert_eq!(edge.register(id, name, token).await.0, 200);
    }
    let seller = Twin::new(&edge, "seller-box", GOOD_TOKEN);
    let lent = seller.same("/heartbeat", json!({ "llm_mib": 2048 })).await;
    assert_eq!(lent.0, 204);
    set_payout(&edge, 1).await;
    (edge, chain)
}

/// The chain shows the quoted taps opened by `payer`, who has 50 dollars in
/// the escrow and asked for one back.
fn open_taps(chain: &Chain, quote: &Value, payer: &str) {
    let payer = address_bytes(payer).expect("an address");
    let word = |address: &str| format!("{:0>64}", &address[2..]);
    let now = u128::from(losos_registrar::market::now_secs());
    let data = |bytes: Vec<u8>| format!("0x{}", hex(&bytes));
    chain.set(|state| {
        for tap in quote["taps"].as_array().expect("taps") {
            let rate = tap["rate"].as_str().and_then(|rate| rate.parse().ok());
            let fee = quote["feeBps"].as_u64().expect("the fee");
            let answer = [
                word(&format!("0x{}", hex(&payer))),
                word(tap["seller"].as_str().expect("a seller")),
                word_u(rate.expect("a rate")),
                word_u(u128::from(fee)),
                word_u(now),
                word_u(0),
            ];
            let key = tap_key(payer, tap["key"].as_str().expect("a key"));
            let raw = tap["id"].as_str().expect("an id");
            for key in [key, tap_key(payer, raw)] {
                let said = json!(format!("0x{}", answer.concat()));
                state.calls_mut().insert(data(taps_data(key)), said);
            }
        }
        let balance = json!(format!("0x{}", word_u(50_000_000)));
        state
            .calls_mut()
            .insert(data(balances_data(payer)), balance);
        let ask = json!(format!("0x{}{}", word_u(1_000_000), word_u(now)));
        state.calls_mut().insert(data(withdrawals_data(payer)), ask);
    });
}

#[tokio::test]
async fn a_model_is_quoted_opened_shown_and_stopped() {
    let (edge, chain) = start("graph-llm").await;
    let (seller, buyer) = (
        Twin::new(&edge, "seller-box", GOOD_TOKEN),
        Twin::new(&edge, "buyer-box", OTHER_TOKEN),
    );
    let (status, shown) = buyer.same("/market/llm/models", json!({})).await;
    assert_eq!(status, 200, "{shown}");
    assert_eq!(shown["models"][0]["group"], "ready", "{shown}");

    let ask = json!({ "model": "small", "spendPerHour": "1000000" });
    let fresh = ["meter", "id", "key", "openBefore"];
    let (status, quote) = buyer.same_but("/market/taps", ask, &fresh).await;
    assert_eq!(status, 200, "{quote}");
    let payer = wallet(9).1;
    let confirm = json!({ "meter": quote["meter"], "wallet": payer });
    let early = buyer.same("/market/taps/confirm", confirm.clone()).await;
    assert_eq!(early.0, 409, "{early:?}");
    open_taps(&chain, &quote, &payer);
    let (status, opened) = buyer.same("/market/taps/confirm", confirm).await;
    assert_eq!((status, &opened["state"]), (200, &json!("open")));

    let (_, shown) = buyer.same("/market/llm/models", json!({})).await;
    let balance = &shown["wallets"][0];
    assert_eq!(balance["balance"], 50_000_000, "{shown}");
    assert!(balance["runwaySecs"].is_number(), "{shown}");
    let mut meters = shown["meters"].as_array().expect("meters").iter();
    assert!(
        meters.any(|meter| meter["wallet"] == json!(payer)),
        "{shown}"
    );
    let (_, lends) = seller.same("/market/llm/models", json!({})).await;
    assert_eq!(lends["lending"]["model"], "small", "{lends}");

    let stop = json!({ "meter": quote["meter"] });
    let (status, stopped) = buyer.same("/market/taps/stop", stop).await;
    assert_eq!(status, 200, "{stopped}");
    edge.shutdown().await;
}
