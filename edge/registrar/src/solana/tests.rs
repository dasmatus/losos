use super::*;

fn mint() -> &'static str {
    "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU"
}
fn seller() -> &'static str {
    "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM"
}
fn treasury() -> &'static str {
    "5ZWj7a1f8tWkjBESHKgrLmXshuXxqeY9SYcfbshpAqPG"
}
fn buyer() -> &'static str {
    "HN7cABqLq46Es1jh92dQQisAq662SmxELLLsHHe4YWrH"
}
fn memo() -> &'static str {
    "0x6b0e8e7b0d3b1b8a1c0ef4a7d0b5a3b38f0f74d7fd2c3b3a6f3b1c0e9d8f7a6b"
}

#[test]
fn base58_round_trips_and_keeps_leading_zeros() {
    for raw in ["11111111111111111111111111111111", mint(), seller(), "1112"] {
        let bytes = base58_decode(raw).unwrap();
        assert_eq!(base58_encode(&bytes), raw);
    }
    assert_eq!(
        base58_decode("11111111111111111111111111111111").unwrap(),
        vec![0; 32]
    );
    assert_eq!(base58_decode("0OIl"), None);
    assert_eq!(normalize_address(mint()).as_deref(), Some(mint()));
    assert_eq!(normalize_address("1112"), None);
}

#[test]
fn a_payout_signature_is_the_addresses_ed25519_signature() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let pair = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
    let address = base58_encode(pair.public_key().as_ref());
    let message = crate::stablecoin::payout_message("solana-devnet", &address);
    let signature = base58_encode(pair.sign(message.as_bytes()).as_ref());
    assert!(verify_message(message.as_bytes(), &address, &signature));
    // The live network is a different message.
    let live = crate::stablecoin::payout_message("solana", &address);
    assert!(!verify_message(live.as_bytes(), &address, &signature));
    assert!(!verify_message(message.as_bytes(), seller(), &signature));
}

#[test]
fn only_a_signed_transaction_is_sent() {
    let wire = "A".repeat(400);
    assert!(wire_tx_ok(&json!([wire, { "encoding": "base64" }])));
    assert!(!wire_tx_ok(&json!([])));
    assert!(!wire_tx_ok(&json!(["AAAA"])));
    assert!(!wire_tx_ok(&json!(["A".repeat(2000)])));
    assert!(!wire_tx_ok(&json!([format!("{wire}\"")])));
    assert!(!wire_tx_ok(&json!([wire, "base64"])));
}

fn balance(index: u64, owner: &str, amount: u64) -> Value {
    json!({
        "accountIndex": index,
        "mint": mint(),
        "owner": owner,
        "programId": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
        "uiTokenAmount": { "amount": amount.to_string(), "decimals": 6 }
    })
}

fn paid_tx(memo: &str, seller_gets: u64, fee: u64) -> Value {
    json!({
        "slot": 120,
        "meta": {
            "err": null,
            "preTokenBalances": [balance(1, buyer(), 50_000_000)],
            "postTokenBalances": [
                balance(1, buyer(), 50_000_000 - seller_gets - fee),
                balance(2, seller(), seller_gets),
                balance(3, treasury(), fee)
            ]
        },
        "transaction": { "message": { "instructions": [
            { "program": "spl-associated-token-account", "parsed": { "type": "createIdempotent" } },
            { "program": "spl-token", "parsed": { "type": "transferChecked" } },
            { "program": "spl-memo", "programId": MEMO_PROGRAM, "parsed": memo }
        ] } }
    })
}

fn expected() -> ExpectedTransfer {
    ExpectedTransfer {
        mint: mint().to_string(),
        seller: seller().to_string(),
        treasury: treasury().to_string(),
        seller_amount: 5_760_000,
        fee: 240_000,
        memo: memo().to_string(),
    }
}

#[test]
fn a_transfer_counts_only_with_the_memo_and_the_exact_split() {
    assert_eq!(
        transfer_matches(&paid_tx(memo(), 5_760_000, 240_000), &expected()),
        Ok(())
    );
    let other_memo = memo().replace("6b0e", "0000");
    assert_eq!(
        transfer_matches(&paid_tx(&other_memo, 5_760_000, 240_000), &expected()),
        Err("the transaction does not pay this order")
    );
    assert_eq!(
        transfer_matches(&paid_tx(memo(), 6_000_000, 0), &expected()),
        Err("the payment amount is not the order's")
    );
    assert_eq!(
        transfer_matches(&paid_tx(memo(), 5_760_000, 200_000), &expected()),
        Err("the payment amount is not the order's")
    );
    let mut failed = paid_tx(memo(), 5_760_000, 240_000);
    failed["meta"]["err"] = json!({ "InstructionError": [1, "Custom"] });
    assert_eq!(
        transfer_matches(&failed, &expected()),
        Err("the transaction failed")
    );
    // Some other token than Circle's USDC does not count.
    let mut fake = paid_tx(memo(), 5_760_000, 240_000);
    for b in fake["meta"]["postTokenBalances"].as_array_mut().unwrap() {
        b["mint"] = json!(treasury());
    }
    assert_eq!(
        transfer_matches(&fake, &expected()),
        Err("the payment amount is not the order's")
    );
}

#[test]
fn a_seller_account_with_money_in_it_counts_only_the_increase() {
    let mut tx = paid_tx(memo(), 5_760_000, 240_000);
    tx["meta"]["preTokenBalances"]
        .as_array_mut()
        .unwrap()
        .push(balance(2, seller(), 1_000_000));
    tx["meta"]["postTokenBalances"][1] = balance(2, seller(), 6_760_000);
    assert_eq!(transfer_matches(&tx, &expected()), Ok(()));
}

/// A real devnet-shaped transaction the admin page's payer sent to a
/// local validator. Unset, the test does nothing, so `cargo test` stays
/// offline.
#[test]
fn a_validator_transaction_pays_the_order_it_names() {
    let Ok(path) = std::env::var("LOSOS_SOLANA_TX") else {
        return;
    };
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("tx file")).unwrap();
    let expected = ExpectedTransfer {
        mint: meta["mint"].as_str().unwrap().to_string(),
        seller: meta["seller"].as_str().unwrap().to_string(),
        treasury: meta["treasury"].as_str().unwrap().to_string(),
        seller_amount: meta["seller_amount"].as_str().unwrap().parse().unwrap(),
        fee: meta["fee"].as_str().unwrap().parse().unwrap(),
        memo: meta["memo"].as_str().unwrap().to_string(),
    };
    transfer_matches(&meta["tx"], &expected).unwrap();
}
