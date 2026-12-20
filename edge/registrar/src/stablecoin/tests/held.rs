use super::*;

fn buyer_box() -> &'static str {
    "0x6666666666666666666666666666666666666666"
}
fn seller_box() -> &'static str {
    "0x7777777777777777777777777777777777777777"
}

fn held_receipt(deposit: u64, order: [u8; 32], seller: &str, gross: u128, fee: u128) -> Value {
    held_receipt_boxes(
        deposit,
        order,
        seller,
        gross,
        fee,
        buyer_box(),
        seller_box(),
    )
}

fn held_receipt_boxes(
    deposit: u64,
    order: [u8; 32],
    seller: &str,
    gross: u128,
    fee: u128,
    buyer_box: &str,
    seller_box: &str,
) -> Value {
    let topic0 = format!("0x{}", to_hex(&keccak256(HELD)));
    json!({
        "status": "0x1",
        "logs": [{
            "address": "0x1111111111111111111111111111111111111111",
            "topics": [
                topic0,
                format!("0x{}", to_hex(&pad_u128(u128::from(deposit)))),
                format!("0x{}", to_hex(&order)),
                "0x0000000000000000000000003333333333333333333333333333333333333333",
            ],
            "data": format!(
                "0x000000000000000000000000{}{}{}{}000000000000000000000000{}000000000000000000000000{}",
                &seller[2..],
                to_hex(&pad_u128(gross)),
                to_hex(&pad_u128(fee)),
                to_hex(&pad_u128(1_700_086_400)),
                &buyer_box[2..],
                &seller_box[2..],
            ),
        }],
    })
}

#[test]
fn a_held_log_matches_only_the_recorded_order() {
    let order = order_id_hash("ord_abc");
    let expected = ExpectedPayment {
        pay: decode_address("0x1111111111111111111111111111111111111111").unwrap(),
        seller: decode_address("0x2222222222222222222222222222222222222222").unwrap(),
        order_id_hash: order,
        gross: 20_000_000,
        fee: 800_000,
        deadline: 1_700_086_400,
        buyer_box: decode_address(buyer_box()).unwrap(),
        seller_box: decode_address(seller_box()).unwrap(),
    };
    let seller = "0x2222222222222222222222222222222222222222";
    let receipt = held_receipt(7, order, seller, 20_000_000, 800_000);
    assert_eq!(payment_matches(&receipt, &expected), Ok(7), "{receipt}");
    // A buyer who names a key of their own for the seller's box would
    // hold two of the three; one who swaps the two, the same.
    let stranger = "0x8888888888888888888888888888888888888888";
    for (b, s) in [
        (buyer_box(), stranger),
        (stranger, seller_box()),
        (seller_box(), buyer_box()),
    ] {
        let other = held_receipt_boxes(7, order, seller, 20_000_000, 800_000, b, s);
        assert_eq!(
            payment_matches(&other, &expected),
            Err("the payment names other boxes than the invoice")
        );
    }

    let short = held_receipt(7, order, seller, 1, 800_000);
    assert_eq!(
        payment_matches(&short, &expected),
        Err("the payment amount is not the order's")
    );
    let elsewhere = held_receipt(
        7,
        order,
        "0x5555555555555555555555555555555555555555",
        20_000_000,
        800_000,
    );
    assert_eq!(
        payment_matches(&elsewhere, &expected),
        Err("the payment went to a different seller")
    );
    let other_order = held_receipt(7, order_id_hash("ord_xyz"), seller, 20_000_000, 800_000);
    assert_eq!(
        payment_matches(&other_order, &expected),
        Err("the transaction does not pay this order")
    );
    let mut later = expected.clone();
    later.deadline += 1;
    assert_eq!(
        payment_matches(&receipt, &later),
        Err("the payment's refund deadline is not the invoice's")
    );
    // A log from any other contract is not the escrow's.
    let mut forged = receipt.clone();
    forged["logs"][0]["address"] = json!("0x9999999999999999999999999999999999999999");
    assert_eq!(
        payment_matches(&forged, &expected),
        Err("the transaction does not pay this order")
    );
    let mut failed = receipt.clone();
    failed["status"] = json!("0x0");
    assert_eq!(
        payment_matches(&failed, &expected),
        Err("the transaction failed")
    );
}

#[test]
fn only_a_wallet_on_this_chain_is_paid_out() {
    let o = opts();
    let seller = decode_address("0x2222222222222222222222222222222222222222").unwrap();
    assert_eq!(seller_can_receive(&o, seller, &json!("0x")), Ok(()));
    // An account delegated under EIP-7702 is still its key holder's.
    let delegated = format!("0xef0100{}", "ab".repeat(20));
    assert_eq!(seller_can_receive(&o, seller, &json!(delegated)), Ok(()));
    assert_eq!(
        seller_can_receive(&o, seller, &json!("0x6080604052")),
        Err("the seller's payout address is a contract on this network")
    );
    for special in [
        "0x0000000000000000000000000000000000000000",
        USDC_BASE_SEPOLIA,
        "0x1111111111111111111111111111111111111111",
        "0x4444444444444444444444444444444444444444",
    ] {
        assert_eq!(
            seller_can_receive(&o, decode_address(special).unwrap(), &json!("0x")),
            Err("the seller's payout address is not a wallet"),
            "{special}"
        );
    }
}

#[test]
fn the_invoice_names_the_refund_deadline() {
    let usdc = UsdcOpts {
        chains: vec![opts()],
        ens_rpc_file: None,
        price_sources: [
            crate::coins::PriceSource::kraken(),
            crate::coins::PriceSource::coingecko(),
        ],
        releaser_file: None,
    };
    let pay_to = PayTo {
        evm: Some("0x2222222222222222222222222222222222222222"),
        solana: None,
    };
    let boxes = crate::escrow_boxes::OrderBoxes {
        buyer: crate::escrow_boxes::BoxKeys::parse(buyer_box(), None).unwrap(),
        seller: crate::escrow_boxes::BoxKeys::parse(seller_box(), None).unwrap(),
    };
    let i = invoice(&usdc, "ord_1", pay_to, Some(&boxes), 100, 4, 1_000);
    assert_eq!(i.deadline, 1_000 + ESCROW_REFUND_AFTER_SECS);
    assert_eq!(i.chains[0].buyer_box.as_deref(), Some(buyer_box()));
    assert_eq!(i.chains[0].seller_box.as_deref(), Some(seller_box()));
    // Without the boxes' keys an escrowed network cannot be paid.
    assert_eq!(
        invoice(&usdc, "ord_1", pay_to, None, 100, 4, 1_000).chains,
        [] as [crate::stablecoin::InvoiceChain; 0]
    );
}
