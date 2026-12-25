use super::*;
use k256::ecdsa::SigningKey;

fn key() -> [u8; 32] {
    let mut secret = [0u8; 32];
    secret[31] = 7;
    secret
}

fn address_of_key() -> String {
    let key = SigningKey::from_bytes((&key()).into()).unwrap();
    address_of(&VerifyingKey::from(&key))
}

/// A stand-in for ENS's gateway: it answers `0x` + the sender's last
/// byte twice, or with `reply` when one is given.
async fn gateway(reply: Option<Value>) -> String {
    use axum::{routing::post, Json, Router};
    let app = Router::new().route(
        "/",
        post(move |Json(body): Json<Value>| {
            let reply = reply.clone();
            async move {
                Json(reply.unwrap_or_else(|| {
                    let sender = body["sender"].as_str().unwrap_or_default();
                    let data = body["data"].as_str().unwrap_or_default();
                    json!({ "data": format!("0x{}{}", &sender[40..], &data[2..]) })
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

#[tokio::test]
async fn an_offchain_lookup_goes_to_the_gateway_and_back_as_rpc() {
    let url = gateway(None).await;
    let sender = "0xF142B308cF687d4358410a4cB885513b30A42025";
    let reply = forward_ccip(&url, &json!([sender, "0xabcd"]), &json!(7))
        .await
        .unwrap();
    // The gateway saw the sender in lowercase and the calldata as sent.
    assert_eq!(
        reply,
        json!({ "jsonrpc": "2.0", "id": 7, "result": "0x25abcd" })
    );
}

#[tokio::test]
async fn an_offchain_lookup_is_an_address_and_calldata() {
    let url = gateway(None).await;
    let sender = "0xf142b308cf687d4358410a4cb885513b30a42025";
    for params in [
        json!([]),
        json!([sender]),
        json!([sender, "0xab", "extra"]),
        json!(["0x1234", "0xab"]),
        json!([sender, "abcd"]),
        json!([sender, "0xabc"]),
        json!([sender, "0xzz"]),
        json!([sender, format!("0x{}", "00".repeat(MAX_CCIP_DATA + 1))]),
        json!({ "sender": sender, "data": "0x" }),
    ] {
        let err = forward_ccip(&url, &params, &json!(1)).await.unwrap_err();
        assert!(matches!(err, MarketError::Invalid(_)), "{params}: {err:?}");
    }
}

#[tokio::test]
async fn a_gateway_answer_that_is_not_hex_is_refused() {
    let sender = "0xf142b308cf687d4358410a4cb885513b30a42025";
    for reply in [json!({}), json!({ "data": "nope" }), json!({ "data": 5 })] {
        let url = gateway(Some(reply.clone())).await;
        let err = forward_ccip(&url, &json!([sender, "0x00"]), &json!(1))
            .await
            .unwrap_err();
        assert!(matches!(err, MarketError::Conflict(_)), "{reply}: {err:?}");
    }
    // Nothing listening.
    let err = forward_ccip("http://127.0.0.1:9/", &json!([sender, "0x00"]), &json!(1))
        .await
        .unwrap_err();
    assert!(matches!(err, MarketError::Conflict(_)));
}

/// The calls viem makes to send a transaction and wait for its receipt,
/// the same list lososd relays.
#[test]
fn the_wallet_can_send_and_wait_through_the_relay() {
    for method in [
        "eth_chainId",
        "eth_blockNumber",
        "eth_call",
        "eth_estimateGas",
        "eth_getBlockByNumber",
        "eth_maxPriorityFeePerGas",
        "eth_getTransactionCount",
        "eth_sendRawTransaction",
        "eth_getTransactionByHash",
        "eth_getTransactionReceipt",
    ] {
        assert!(Relay::Evm.allows(method), "{method} is forwarded");
    }
}

#[test]
fn a_payout_signature_recovers_the_signing_address() {
    let address = address_of_key();
    let message = payout_message(BASE_SEPOLIA, &address);
    let signature = testing::sign_personal(&key(), message.as_bytes());
    assert_eq!(
        recover_address(message.as_bytes(), &signature).as_deref(),
        Some(address.as_str())
    );
    // A signature for the other chain is a different message.
    let other = payout_message(BASE, &address);
    assert_ne!(
        recover_address(other.as_bytes(), &signature).as_deref(),
        Some(address.as_str())
    );
}

#[test]
fn one_cent_is_ten_thousand_usdc_base_units() {
    assert_eq!(cents_to_usdc(1), 10_000);
    assert_eq!(cents_to_usdc(50), 500_000);
    assert_eq!(cents_to_usdc(2000), 20_000_000);
}

#[test]
fn the_rpc_url_is_https_or_a_loopback_node() {
    assert!(rpc_url_ok("https://base-sepolia.g.alchemy.com/v2/secret"));
    assert!(!rpc_url_ok("http://example.com/v2/secret"));
    assert!(!rpc_url_ok("https://user:secret@example.com/"));
    assert!(!rpc_url_ok("https://example.com/v2/secret key"));
    assert!(!rpc_url_ok("file:///etc/passwd"));
    // Plain http only reaches a node on this machine.
    assert!(rpc_url_ok("http://127.0.0.1:8545"));
    assert!(rpc_url_ok("http://localhost:8545/"));
    assert!(!rpc_url_ok("http://127.0.0.1.example.com:8545"));
    assert!(!rpc_url_ok("http://10.0.0.5:8545"));
}

fn opts() -> UsdcChain {
    UsdcChain {
        network: network("base-sepolia").unwrap(),
        rpc_file: String::new(),
        pay: Some("0x1111111111111111111111111111111111111111".to_string()),
        treasury: "0x4444444444444444444444444444444444444444".to_string(),
        genesis: None,
    }
}

fn pad_u128(n: u128) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[16..].copy_from_slice(&n.to_be_bytes());
    out
}

mod chain;
mod held;
mod transfers;
