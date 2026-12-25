//! What a wallet may call through the box.

use super::*;

/// Every call viem makes to send a transaction and wait for its receipt.
/// One missing method fails the payment after the money has moved.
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
        let op = Op::Rpc {
            method: method.to_string(),
            params: "[]".to_string(),
            network: None,
        };
        assert!(op.validate().is_ok(), "{method} is relayed");
    }
}

/// What the Solana payer calls: a blockhash, the accounts it may have to
/// create, the send, and the wait.
#[test]
fn a_solana_wallet_can_send_and_wait_through_the_relay() {
    let rpc = |method: &str, network: Option<&str>| Op::Rpc {
        method: method.to_string(),
        params: "[]".to_string(),
        network: network.map(str::to_string),
    };
    for method in [
        "getLatestBlockhash",
        "getTokenAccountBalance",
        "getBalance",
        "sendTransaction",
        "getSignatureStatuses",
    ] {
        assert!(
            rpc(method, Some("solana-devnet")).validate().is_ok(),
            "{method}"
        );
        // Not to an EVM chain.
        assert!(
            rpc(method, Some("base-sepolia")).validate().is_err(),
            "{method}"
        );
    }
    assert!(rpc("eth_sendRawTransaction", Some("solana-devnet"))
        .validate()
        .is_err());
    assert!(rpc("eth_call", Some("ens")).validate().is_ok());
    // The offchain step of a name lookup, for ENS only.
    assert!(rpc("ens_ccipRead", Some("ens")).validate().is_ok());
    assert!(rpc("ens_ccipRead", Some("base")).validate().is_err());
    assert!(rpc("ens_ccipRead", None).validate().is_err());
    assert!(rpc("eth_call", Some("../x")).validate().is_err());
    let body = rpc("getSlot", Some("solana-devnet"))
        .body("appliance-1", "tok")
        .unwrap();
    let doc: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(doc["network"], "solana-devnet");
    assert_eq!(doc["method"], "getSlot");

    let sig = "5".repeat(87);
    let confirm = |tx: &str, network: Option<&str>| Op::Confirm {
        order_id: "ord_ab12".to_string(),
        tx: tx.to_string(),
        network: network.map(str::to_string),
    };
    assert!(confirm(&sig, Some("solana-devnet")).validate().is_ok());
    assert!(confirm(&sig, None).validate().is_err());
    let hash = format!("0x{}", "ab".repeat(32));
    assert!(confirm(&hash, Some("arbitrum-sepolia")).validate().is_ok());
    assert!(confirm(&hash, Some("solana-devnet")).validate().is_err());

    let fees = |tx: &str, network: Option<&str>| Op::FeePay {
        tx: tx.to_string(),
        network: network.map(str::to_string),
    };
    assert!(fees(&hash, None).validate().is_ok());
    assert!(fees(&hash, Some("base-sepolia")).validate().is_ok());
    assert_eq!(
        fees(&sig, Some("solana-devnet")).validate(),
        Err("coin fees are paid in USDC on an EVM network")
    );
    assert!(fees(&sig, None).validate().is_err());
    assert!(fees(&hash, Some("../x")).validate().is_err());
    assert_eq!(fees(&hash, None).route(), ("POST", "/market/fees/pay"));
    let doc: Value = serde_json::from_str(
        &fees(&hash, Some("base"))
            .body("appliance-1", "tok")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(doc["tx"], hash);
    assert_eq!(doc["network"], "base");
    assert_eq!(doc["token"], "tok");
    let doc: Value =
        serde_json::from_str(&fees(&hash, None).body("appliance-1", "tok").unwrap()).unwrap();
    assert!(doc.get("network").is_none());
}

/// A Solana address is paid only as one, with a signature of its own shape.
#[test]
fn a_solana_payout_names_its_family() {
    let sig = "5".repeat(87);
    let payout = |address: &str, signature: &str, family: Option<&str>| Op::Payout {
        address: address.to_string(),
        signature: signature.to_string(),
        family: family.map(str::to_string),
        box_uuid: None,
    };
    let key = "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM";
    assert!(payout(key, &sig, Some("solana")).validate().is_ok());
    assert!(payout(key, &sig, None).validate().is_err());
    assert!(payout("0OIl".repeat(10).as_str(), &sig, Some("solana"))
        .validate()
        .is_err());
    assert!(payout(key, &sig, Some("bitcoin")).validate().is_err());
}
