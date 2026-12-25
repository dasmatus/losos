use super::*;

#[test]
fn state_response_never_carries_the_rebuild_record() {
    let mut f = FakeLosos::new();
    cmd_change(&mut f, Mode::Mesh).unwrap();
    let out = cmd_state(&mut f).unwrap();
    assert!(out.get("rebuild").is_none());
    assert_eq!(out["mode"], "mesh");
    assert_eq!(out["sharing"], true);
}

#[test]
fn the_escrow_pass_signs_only_what_pays_this_boxs_owner() {
    use crate::market::Op;
    let mut f = market_fake();
    let keys = f.escrow_keys().unwrap().unwrap();
    let decision = |refund: &str, order: &str| {
        serde_json::json!({
            "network": "base", "family": "evm", "chainId": 8453,
            "escrow": "0x5615deb798bb3e4dfa0139dfa1b3d433cc23b72f", "deposit": 4,
            "side": "seller", "step": "release", "refund": refund, "gross": "100",
            "orderId": order,
        })
    };
    f.market_routes_mut().insert(
        "POST /market/escrow/decisions".to_string(),
        (
            200,
            serde_json::json!([
                decision("0", "ord_sold"),
                // The edge asks this box, the buyer, to release: refused.
                decision("0", "ord_bought"),
                decision("100", "ord_bought"),
            ])
            .to_string(),
        ),
    );
    f.market_routes_mut().insert(
        "POST /market/account".to_string(),
        (
            200,
            r#"{"purchases":[{"id":"ord_bought"}],"sales":[{"id":"ord_sold"}]}"#.to_string(),
        ),
    );
    f.market_routes_mut()
        .insert("POST /market/escrow/sign".to_string(), (204, String::new()));
    assert_eq!(cmd_escrow_pass(&mut f).unwrap(), 2);
    assert_eq!(
        f.market_ops()[0],
        Op::EscrowDecisions {
            evm: keys.evm_address(),
            solana: keys.solana_address(),
        }
    );
    let signed: Vec<_> = f
        .market_ops()
        .iter()
        .filter_map(|op| match op {
            Op::EscrowSign(body) => Some(body["refund"].as_u64().unwrap()),
            _ => None,
        })
        .collect();
    assert_eq!(signed, vec![0, 100]);

    // No escrow key, or no official edge: nothing is asked at all.
    let mut f = market_fake();
    f.set_escrow_seed(None);
    assert_eq!(cmd_escrow_pass(&mut f).unwrap(), 0);
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
    let mut f = FakeLosos::new().with_company_edge();
    assert_eq!(cmd_escrow_pass(&mut f).unwrap(), 0);
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
}

#[test]
fn an_order_registers_the_escrow_keys_and_refuses_an_invoice_naming_others() {
    use crate::market::Op;
    let mut f = market_fake();
    let keys = f.escrow_keys().unwrap().unwrap();
    let order = Op::Order {
        listing_id: "lst_1".to_string(),
        quantity: 2,
    };
    f.market_routes_mut().insert(
        "POST /market/escrow/decisions".to_string(),
        (200, "[]".to_string()),
    );
    f.market_routes_mut().insert(
        "POST /market/orders".to_string(),
        (
            201,
            serde_json::json!({ "order_id": "ord_1", "stablecoin": { "chains": [
                { "network": "base", "buyer_box": keys.evm_address() },
                { "network": "solana", "buyer_box": keys.solana_address() },
            ]}})
            .to_string(),
        ),
    );
    assert_eq!(cmd_market_op(&mut f, &order).unwrap()["order_id"], "ord_1");
    assert!(matches!(f.market_ops()[0], Op::EscrowDecisions { .. }));
    f.market_routes_mut().insert(
        "POST /market/orders".to_string(),
        (
            201,
            serde_json::json!({ "order_id": "ord_2", "stablecoin": { "chains": [
                { "network": "base", "buyer_box": "0x00000000000000000000000000000000000000b1" },
            ]}})
            .to_string(),
        ),
    );
    let err = cmd_market_op(&mut f, &order).unwrap_err().to_string();
    assert!(err.contains("another key"), "{err}");
}

#[test]
fn the_market_pane_gets_the_shelf_and_the_account_together() {
    let mut f = market_fake();
    let out = cmd_market(&mut f).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["listings"][0]["id"], "lst_1");
    assert_eq!(out["account"]["seller_ready"], false);
}
