//! Hardware orders.

use super::*;
use crate::hardware_order::{Line, Shipping};

fn order() -> HardwareOrder {
    HardwareOrder::build()
        .items(vec![Line::new("box".into(), 2)])
        .ship(
            Shipping::build()
                .name("Jana Novak".into())
                .street("Hlavna 1".into())
                .city("Bratislava".into())
                .postal("81101".into())
                .country("SK".into())
                .done(),
        )
        .from(format!("0x{}", "ab".repeat(20)))
        .done()
}

#[test]
fn a_complete_order_passes_and_anything_odd_is_refused() {
    assert_eq!(order().validate(), Ok(()));
    let refused = |change: fn(&mut HardwareOrder)| {
        let mut o = order();
        change(&mut o);
        o.validate().is_err()
    };
    assert!(refused(|o| o.items_mut().clear()));
    assert!(refused(|o| o.items_mut()[0].set_quantity(0)));
    assert!(refused(|o| o.items_mut()[0].set_quantity(21)));
    assert!(refused(|o| o.items_mut()[0].set_sku("../x".into())));
    assert!(refused(|o| o.set_items(vec![o.items()[0].clone(); 9])));
    assert!(refused(|o| o.set_from("nope".into())));
    assert!(refused(|o| o.ship_mut().set_street(" ".into())));
    assert!(refused(|o| o.ship_mut().set_city("a\nb".into())));
    assert!(refused(|o| o.ship_mut().set_country("sk".into())));
}

#[test]
fn a_hardware_order_goes_out_as_the_edge_takes_it() {
    let doc = json!({
        "items": [{ "sku": "box", "quantity": 3 }],
        "ship": { "name": "J", "street": "S 1", "city": "C", "postal": "1", "country": "SK" },
        "from": format!("0x{}", "ab".repeat(20)),
    });
    let op = Op::HardwareOrder(serde_json::from_value(doc.clone()).unwrap());
    assert!(op.validate().is_ok());
    assert_eq!(op.route(), ("POST", "/market/hardware/orders"));
    let mut expected = doc;
    expected["appliance_id"] = json!("box");
    expected["token"] = json!("tok");
    let body: Value = serde_json::from_str(&op.body("box", "tok").unwrap()).unwrap();
    assert_eq!(body, expected);
    assert_eq!(Op::Hardware.route(), ("GET", "/market/hardware"));
    assert_eq!(Op::Hardware.body("box", "tok"), None);

    let pay = |id: &str, network: Option<&str>| Op::HardwarePay {
        order_id: id.to_string(),
        tx: format!("0x{}", "cd".repeat(32)),
        network: network.map(str::to_string),
    };
    let id = format!("hw_{}", "0a".repeat(12));
    assert!(pay(&id, Some("base-sepolia")).validate().is_ok());
    assert_eq!(pay(&id, None).route(), ("POST", "/market/hardware/pay"));
    assert!(pay("hw_1", None).validate().is_err());
    assert!(pay(&id, Some("solana-devnet")).validate().is_err());
}
