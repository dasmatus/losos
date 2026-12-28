//! Listings, orders, keys and purchases before they leave the box.

use super::*;

#[test]
fn operations_are_validated_before_they_leave_the_box() {
    let list = |kind: &str, p, c| Op::List {
        kind: kind.to_string(),
        unit_price: p,
        capacity: c,
    };
    assert!(list("storage", 100, 10).validate().is_ok());
    assert!(list("compute", 100, 10).validate().is_ok());
    assert!(list("bandwidth", 100, 10).validate().is_err());
    assert!(list("storage", 0, 10).validate().is_err());
    assert!(list("storage", 100, 0).validate().is_err());
    let order = |id: &str, q| Op::Order {
        listing_id: id.to_string(),
        quantity: q,
    };
    assert!(order("lst_ab12", 3).validate().is_ok());
    assert!(order("lst_ab12", 0).validate().is_err());
    assert!(order("../x", 1).validate().is_err());
    assert!(order("", 1).validate().is_err());
    assert!(Op::Close {
        listing_id: "LST".to_string()
    }
    .validate()
    .is_err());
}

#[test]
fn payout_and_coin_key_bodies_carry_the_box_uuid_only_when_set() {
    let id = "3f2b8c1e-7a4d-4e9b-9c15-0d6a2b7e4f31";
    let payout = |box_uuid: Option<&str>| Op::Payout {
        address: format!("0x{}", "ab".repeat(20)),
        signature: format!("0x{}", "cd".repeat(65)),
        family: None,
        box_uuid: box_uuid.map(str::to_string),
    };
    let key = |box_uuid: Option<&str>| Op::CoinKey {
        coin: "zec".to_string(),
        key: "uview1qqqqqqqqqqqqqqqqqqqqqqqq".to_string(),
        view_key: None,
        box_uuid: box_uuid.map(str::to_string),
    };
    for op in [payout(None), key(None)] {
        let doc: Value = serde_json::from_str(&op.body("a", "t").unwrap()).unwrap();
        assert!(doc.get("box_uuid").is_none(), "{doc}");
    }
    for op in [payout(Some(id)), key(Some(id))] {
        assert!(op.validate().is_ok(), "{op:?}");
        let doc: Value = serde_json::from_str(&op.body("a", "t").unwrap()).unwrap();
        assert_eq!(doc["box_uuid"], id);
    }
    assert!(payout(Some("nope")).validate().is_err());
    assert!(key(Some("nope")).validate().is_err());
}

#[test]
fn routes_match_the_registrar() {
    assert_eq!(Op::Browse.route(), ("GET", "/market/listings"));
    assert_eq!(
        Op::Close {
            listing_id: "l".to_string()
        }
        .route(),
        ("POST", "/market/listings/close")
    );
    assert_eq!(Op::Deregister.route(), ("POST", "/deregister"));
    assert_eq!(Op::Release.route(), ("POST", "/market/sales/release"));
    assert!(Op::Release.validate().is_ok());
    let doc: Value = serde_json::from_str(&Op::Release.body("box", "tok").unwrap()).unwrap();
    assert_eq!(doc, json!({ "appliance_id": "box", "token": "tok" }));
    let pay = Op::CoinPay {
        order_id: "ord_1".to_string(),
        coin: "btc".to_string(),
    };
    assert_eq!(pay.route(), ("POST", "/market/coins/pay"));
}

#[test]
fn coin_keys_are_public_keys_only() {
    let key = |coin: &str, key: &str| Op::CoinKey {
        coin: coin.to_string(),
        key: key.to_string(),
        view_key: None,
        box_uuid: None,
    };
    let zpub = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
    assert!(key("btc", zpub).validate().is_ok());
    assert!(key(
        "btc",
        "wpkh([73c5da0a/84h/1h/0h]tpubD6NzVbkrYhZ4X/0/*)#abcdefgh"
    )
    .validate()
    .is_ok());
    assert!(key("doge", zpub).validate().is_err());
    assert!(key(
        "btc",
        "xprvNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOneNotARealKeyOnlyTheShapeOfOne"
    )
    .validate()
    .is_err());
    assert!(key("btc", "wpkh(a b)").validate().is_err());
    assert!(key("btc", "").validate().is_err());
    // Monero needs its view key, and nothing else takes one.
    assert!(key("xmr", "4").validate().is_err());
    let with_view = Op::CoinKey {
        coin: "btc".to_string(),
        key: zpub.to_string(),
        view_key: Some("00".repeat(32)),
        box_uuid: None,
    };
    assert!(with_view.validate().is_err());
    // Zcash takes a unified viewing key alone; a spending key never
    // leaves the box.
    assert!(key("zec", "uview1qqqqqqqqqqqqqqqqqqqqqqqq")
        .validate()
        .is_ok());
    assert!(key("zec", "secret-orchard-sk-main1qqqqqqqqqqqqqqqq")
        .validate()
        .unwrap_err()
        .contains("spending key"));
    assert!(key("zec", zpub).validate().is_err());
    let zec_with_view = Op::CoinKey {
        coin: "zec".to_string(),
        key: "uview1qqqqqqqqqqqqqqqqqqqqqqqq".to_string(),
        view_key: Some("00".repeat(32)),
        box_uuid: None,
    };
    assert!(zec_with_view.validate().is_err());
    let pay = |order: &str, coin: &str| Op::CoinPay {
        order_id: order.to_string(),
        coin: coin.to_string(),
    };
    assert!(pay("ord_1", "btc").validate().is_ok());
    assert!(pay("../x", "btc").validate().is_err());
}

#[test]
fn a_purchase_names_a_wallet_and_euros_and_only_binance_pages_are_followed() {
    let buy = |address: &str, euros: &str| Op::Onramp {
        address: address.to_string(),
        euros: euros.to_string(),
    };
    let wallet = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";
    assert_eq!(buy(wallet, "50").route(), ("POST", "/market/onramp"));
    assert!(buy(wallet, "50").validate().is_ok());
    assert!(buy(wallet, "25.5").validate().is_ok());
    assert!(buy(wallet, "1234567").validate().is_err());
    assert!(buy(wallet, "25.").validate().is_err());
    assert!(buy(wallet, "25,50").validate().is_err());
    assert!(buy("0x1234", "50").validate().is_err());
    let body: Value =
        serde_json::from_str(&buy(wallet, "50").body("mattbox", "t").unwrap()).unwrap();
    assert_eq!(body["euros"], "50");
    assert_eq!(body["address"], wallet);
    let status = Op::OnrampStatus {
        order_id: "0123456789abcdef0123456789abcdef".into(),
    };
    assert!(status.validate().is_ok());
    assert_eq!(status.route(), ("POST", "/market/onramp/status"));
    assert!(Op::OnrampStatus {
        order_id: "../x".into()
    }
    .validate()
    .is_err());

    assert!(Payment::is_binance_page(
        "https://app.binance.com/uni-qr/qccnt?x=1"
    ));
    assert!(Payment::is_binance_page("https://binance.com/en"));
    for bad in [
        "http://app.binance.com/x",
        "https://app.binance.com.evil.example/x",
        "https://evilbinance.com/",
        "https://app.binance.com@evil.example/",
        "https://app.binance.com:444/",
        "https://.binance.com/",
    ] {
        assert!(!Payment::is_binance_page(bad), "{bad}");
    }
}
