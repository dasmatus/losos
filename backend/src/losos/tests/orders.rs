use super::*;

#[test]
fn a_purchase_never_sends_the_browser_to_a_page() {
    use crate::market::Op;
    let order = Op::Order {
        listing_id: "lst_1".to_string(),
        quantity: 2,
    };
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "POST /market/orders".to_string(),
        (201, r#"{"order_id":"ord_1"}"#.to_string()),
    );
    let out = cmd_market_op(&mut f, &order).unwrap();
    assert_eq!(out["order_id"], "ord_1");
    assert_eq!(out["available"], true);

    for page in ["https://pay.example/c/1", "javascript:alert(1)"] {
        f.market_routes_mut().insert(
            "POST /market/orders".to_string(),
            (
                201,
                format!(r#"{{"order_id":"ord_1","checkout_url":"{page}"}}"#),
            ),
        );
        assert!(cmd_market_op(&mut f, &order).is_err(), "{page}");
    }
}

#[test]
fn a_binance_order_hands_on_binances_checkout_and_nothing_else() {
    use crate::market::Op;
    let buy = Op::Onramp {
        address: "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266".to_string(),
        euros: "50".to_string(),
    };
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "POST /market/onramp".to_string(),
        (
            201,
            r#"{"order_id":"0123456789abcdef0123456789abcdef","link":"https://app.binance.com/uni-qr/qccnt?x=1","stage":"open"}"#
                .to_string(),
        ),
    );
    let out = cmd_market_op(&mut f, &buy).unwrap();
    assert_eq!(out["link"], "https://app.binance.com/uni-qr/qccnt?x=1");
    assert_eq!(out["stage"], "open");

    // An edge cannot send the owner's browser anywhere but binance.com.
    for link in ["https://binance.com.evil.example/", "javascript:alert(1)"] {
        f.market_routes_mut().insert(
            "POST /market/onramp".to_string(),
            (201, format!(r#"{{"order_id":"x","link":"{link}"}}"#)),
        );
        assert!(cmd_market_op(&mut f, &buy).is_err(), "{link}");
    }

    // The edge's daily cap is the owner's to wait out, not a fault.
    f.market_routes_mut().insert(
        "POST /market/onramp".to_string(),
        (
            429,
            "this box started too many purchases today; try again tomorrow".to_string(),
        ),
    );
    let refused = cmd_market_op(&mut f, &buy).unwrap_err();
    assert!(
        refused.downcast_ref::<crate::market::Refused>().is_some(),
        "{refused}"
    );
}
