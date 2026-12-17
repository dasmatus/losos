use super::*;

/// A receipt written by `edge/contracts/test-payment.ts` after a real `pay`
/// on anvil. Unset, the test does nothing, so `cargo test` stays offline.
/// The script sets `LOSOS_ANVIL_RECEIPT` and fails if this does not pass.
#[test]
fn an_anvil_receipt_pays_the_order_it_names() {
    let Ok(path) = std::env::var("LOSOS_ANVIL_RECEIPT") else {
        return;
    };
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("receipt file")).unwrap();
    let receipt = meta.get("receipt").unwrap_or(&meta);
    let expected = ExpectedPayment {
        pay: decode_address(meta["pay"].as_str().unwrap()).unwrap(),
        seller: decode_address(meta["seller"].as_str().unwrap()).unwrap(),
        order_id_hash: decode_word(meta["order_id_hash"].as_str().unwrap()).unwrap(),
        gross: meta["gross"].as_str().unwrap().parse().unwrap(),
        fee: meta["fee"].as_str().unwrap().parse().unwrap(),
        deadline: meta["deadline"].as_u64().unwrap(),
        buyer_box: decode_address(meta["buyer_box"].as_str().unwrap()).unwrap(),
        seller_box: decode_address(meta["seller_box"].as_str().unwrap()).unwrap(),
    };
    let deposit = payment_matches(receipt, &expected).unwrap();
    assert_eq!(Some(deposit), meta["deposit"].as_u64());
    if let Some(signature) = meta["payout_signature"].as_str() {
        let message = meta["payout_message"].as_str().expect("payout message");
        let address = meta["payout_address"].as_str().expect("payout address");
        assert_eq!(
            recover_address(message.as_bytes(), signature).as_deref(),
            Some(address)
        );
    }
}

fn transfer_log(token: &str, from: &str, to: &str, value: u128) -> Value {
    let word = |a: &str| format!("0x000000000000000000000000{}", &a[2..]);
    serde_json::json!({
        "address": token,
        "topics": [format!("0x{}", to_hex(&keccak256(TRANSFER))), word(from), word(to)],
        "data": format!("0x{}", to_hex(&pad_u128(value))),
    })
}

#[test]
fn a_fee_payment_is_a_usdc_transfer_from_the_payout_to_the_treasury() {
    let usdc = decode_address(USDC_BASE_SEPOLIA).unwrap();
    let treasury = "0x4444444444444444444444444444444444444444";
    let seller = "0x5555555555555555555555555555555555555555";
    let other = "0x6666666666666666666666666666666666666666";
    let check = |logs: Vec<Value>, status: &str| {
        fee_transfer(
            &serde_json::json!({ "status": status, "logs": logs }),
            usdc,
            decode_address(treasury).unwrap(),
            decode_address(seller).unwrap(),
        )
    };
    // Two transfers in one transaction count together.
    assert_eq!(
        check(
            vec![
                transfer_log(USDC_BASE_SEPOLIA, seller, treasury, 600_000),
                transfer_log(USDC_BASE_SEPOLIA, seller, treasury, 400_000),
            ],
            "0x1"
        ),
        Ok(1_000_000)
    );
    assert_eq!(
        check(
            vec![transfer_log(USDC_BASE_SEPOLIA, seller, treasury, 1)],
            "0x0"
        ),
        Err("the transaction failed")
    );
    // Another token to the treasury is not USDC.
    assert_eq!(
        check(
            vec![transfer_log(other, seller, treasury, 1_000_000)],
            "0x1"
        ),
        Err("the transaction moves no USDC")
    );
    // USDC, but to someone else.
    assert_eq!(
        check(
            vec![transfer_log(USDC_BASE_SEPOLIA, seller, other, 1_000_000)],
            "0x1"
        ),
        Err("the transaction does not pay the edge's treasury")
    );
    // USDC to the treasury from someone else: not this seller's to claim.
    assert_eq!(
        check(
            vec![transfer_log(USDC_BASE_SEPOLIA, other, treasury, 1_000_000)],
            "0x1"
        ),
        Err("the payment did not come from the seller's payout address")
    );
}

/// A USDC transfer to the treasury made by `edge/contracts/test-payment.ts`
/// on anvil, as `transfer` puts it on chain. Unset, the test does
/// nothing, so `cargo test` stays offline.
#[test]
fn an_anvil_fee_transfer_pays_the_treasury() {
    let Ok(path) = std::env::var("LOSOS_ANVIL_FEE_RECEIPT") else {
        return;
    };
    let meta: Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("receipt file")).unwrap();
    let paid = fee_transfer(
        &meta["receipt"],
        decode_address(meta["usdc"].as_str().unwrap()).unwrap(),
        decode_address(meta["treasury"].as_str().unwrap()).unwrap(),
        decode_address(meta["from"].as_str().unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        paid,
        meta["amount"].as_str().unwrap().parse::<u128>().unwrap()
    );
}
