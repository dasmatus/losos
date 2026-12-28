//! The market's orders and what the box's escrow key says about them.

use serde_json::json;

#[test]
fn a_machine_order_is_checked_like_any_other_order() {
    use crate::losos::{cmd_vm_op, Losos};
    use crate::market::Op;
    let mut f = crate::fake::FakeLosos::new();
    let mut state = f.load_state().unwrap();
    state.set_sharing(true);
    f.save_state(&state).unwrap();
    let mine = f.escrow_keys().unwrap().unwrap().evm_address();
    let order = Op::VmOrder {
        listing_id: "lst_2".into(),
        quantity: 1,
        image: "ubuntu-24.04".into(),
        name: "web".into(),
        user_data: None,
    };
    let mut answer = |named: &str| {
        let invoice = json!({ "chains": [{ "network": "base", "buyer_box": named }] });
        let reply = json!({ "order_id": "ord_1", "stablecoin": invoice }).to_string();
        let routes = [
            ("POST /market/escrow/decisions", 200, "[]".to_string()),
            ("POST /market/orders", 201, reply),
        ];
        for (route, status, body) in routes {
            f.market_routes_mut()
                .insert(route.to_string(), (status, body));
        }
        let answered = cmd_vm_op(&mut f, &order);
        (answered, f.market_ops().clone())
    };
    let (ordered, asked) = answer(&mine);
    assert_eq!(ordered.unwrap()["order_id"], "ord_1");
    assert!(matches!(asked[0], Op::EscrowDecisions { .. }));
    let refused = answer("0x00000000000000000000000000000000000000b1").0;
    assert!(refused.unwrap_err().to_string().contains("another key"));
}
