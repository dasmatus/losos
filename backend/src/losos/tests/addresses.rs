use super::*;

#[test]
fn a_payout_address_goes_out_with_the_derived_box_uuid_and_never_the_recovery_code() {
    use crate::market::Op;
    let mut f = market_fake();
    f.market_routes_mut()
        .insert("POST /market/payout".to_string(), (200, "{}".to_string()));
    let code = f.recovery_code().unwrap().into_code();
    // A caller cannot name another box: what it sends is replaced.
    let payout = Op::Payout {
        address: format!("0x{}", "ab".repeat(20)),
        signature: format!("0x{}", "cd".repeat(65)),
        family: None,
        box_uuid: Some("0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d".to_string()),
    };
    cmd_market_op(&mut f, &payout).unwrap();
    let Some(Op::Payout {
        box_uuid: Some(sent),
        ..
    }) = f.market_ops().last().cloned()
    else {
        panic!(
            "the payout went out without a box uuid: {:?}",
            f.market_ops()
        );
    };
    assert_eq!(sent, crate::box_id::BoxId::uuid(&code));
    assert_ne!(sent, *code);
}

#[test]
fn a_coin_key_goes_out_with_the_derived_box_uuid() {
    use crate::market::Op;
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "POST /market/coins/key".to_string(),
        (200, "{}".to_string()),
    );
    let code = f.recovery_code().unwrap().into_code();
    let key = Op::CoinKey {
        coin: "zec".to_string(),
        key: "uview1qqqqqqqqqqqqqqqqqqqqqqqq".to_string(),
        view_key: None,
        box_uuid: None,
    };
    cmd_market_op(&mut f, &key).unwrap();
    let Some(Op::CoinKey {
        box_uuid: Some(sent),
        ..
    }) = f.market_ops().last().cloned()
    else {
        panic!(
            "the coin key went out without a box uuid: {:?}",
            f.market_ops()
        );
    };
    assert_eq!(sent, crate::box_id::BoxId::uuid(&code));
}

#[test]
fn the_lab_order_button_asks_nothing_while_it_is_off() {
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "GET /market/hardware".to_string(),
        (200, r#"{"currency":"eur","items":[]}"#.to_string()),
    );
    assert_eq!(
        cmd_lab_order(&mut f, false).unwrap(),
        serde_json::json!({ "enabled": false })
    );
    let e = cmd_lab_order_op(&mut f, false, &hardware_order()).unwrap_err();
    assert_eq!(
        e.downcast_ref::<crate::market::Refused>().unwrap().status(),
        409
    );
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);

    let out = cmd_lab_order(&mut f, true).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["catalogue"]["currency"], "eur");
    let mut f = market_fake();
    assert_eq!(cmd_lab_order(&mut f, true).unwrap()["reason"], "notSold");
    let mut f = market_fake().with_company_edge();
    assert_eq!(
        cmd_lab_order(&mut f, true).unwrap()["reason"],
        "noOfficialEdge"
    );
}

fn hardware_order() -> crate::market::Op {
    crate::market::Op::HardwareOrder(
        serde_json::from_value(serde_json::json!({
            "items": [{ "sku": "box", "quantity": 2 }],
            "ship": { "name": "J", "street": "S 1", "city": "C", "postal": "1", "country": "SK" },
            "from": format!("0x{}", "ab".repeat(20)),
        }))
        .unwrap(),
    )
}

#[test]
fn a_lab_order_comes_back_as_a_usdc_invoice_and_never_as_a_page() {
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "POST /market/hardware/orders".to_string(),
        (
            201,
            r#"{"order_id":"hw_1","amount":89800,"currency":"usd","chains":[]}"#.to_string(),
        ),
    );
    let invoice = cmd_lab_order_op(&mut f, true, &hardware_order()).unwrap();
    assert_eq!(invoice["amount"], 89800);
    f.market_routes_mut().insert(
        "POST /market/hardware/orders".to_string(),
        (
            201,
            r#"{"checkout_url":"https://evil.example/pay"}"#.to_string(),
        ),
    );
    assert!(cmd_lab_order_op(&mut f, true, &hardware_order()).is_err());
    assert!(cmd_lab_order_op(&mut f, true, &crate::market::Op::Browse).is_err());
}
