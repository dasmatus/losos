use super::*;

fn order() -> HardwareOrder {
    HardwareOrder {
        items: vec![Line {
            sku: "box".into(),
            quantity: 2,
        }],
        ship: Shipping {
            name: "Jana Novak".into(),
            street: "Hlavna 1".into(),
            city: "Bratislava".into(),
            postal: "81101".into(),
            country: "SK".into(),
        },
        from: format!("0x{}", "ab".repeat(20)),
    }
}

#[test]
fn a_complete_order_passes_and_anything_odd_is_refused() {
    assert_eq!(order().validate(), Ok(()));
    let refused = |change: fn(&mut HardwareOrder)| {
        let mut o = order();
        change(&mut o);
        o.validate().is_err()
    };
    assert!(refused(|o| o.items.clear()));
    assert!(refused(|o| o.items[0].quantity = 0));
    assert!(refused(|o| o.items[0].quantity = 21));
    assert!(refused(|o| o.items[0].sku = "../x".into()));
    assert!(refused(|o| o.items = vec![o.items[0].clone(); 9]));
    assert!(refused(|o| o.from = "nope".into()));
    assert!(refused(|o| o.ship.street = " ".into()));
    assert!(refused(|o| o.ship.city = "a\nb".into()));
    assert!(refused(|o| o.ship.country = "sk".into()));
}
