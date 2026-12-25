use super::*;

#[test]
fn a_bad_market_request_never_leaves_the_box() {
    use crate::market::{Op, Refused};
    let mut f = market_fake();
    let e = cmd_market_op(
        &mut f,
        &Op::Order {
            listing_id: "../x".to_string(),
            quantity: 1,
        },
    )
    .unwrap_err();
    assert_eq!(e.downcast_ref::<Refused>().unwrap().status(), 400);
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
}

#[test]
fn a_refusal_from_the_registrar_reaches_the_owner_in_its_own_words() {
    use crate::market::{Op, Refused};
    let mut f = market_fake();
    f.market_routes_mut().insert(
        "POST /market/listings".to_string(),
        (
            409,
            "only an appliance sharing its compute on the mesh can sell it".to_string(),
        ),
    );
    let e = cmd_market_op(
        &mut f,
        &Op::List {
            kind: "compute".to_string(),
            unit_price: 100,
            capacity: 4,
        },
    )
    .unwrap_err();
    let r = e.downcast_ref::<Refused>().unwrap();
    assert_eq!(r.status(), 409);
    assert!(r.message().contains("sharing its compute"));
}

#[test]
fn nothing_shared_only_with_local_gateways_is_sold() {
    use crate::market::{Op, Refused};
    let list = || Op::List {
        kind: "storage".to_string(),
        unit_price: 100,
        capacity: 4,
    };
    let mut f = market_fake();
    f.set_config(Patch::new("sharingMyStorage", false).into_lines(f.config()));
    f.set_config(Patch::new("sharingLocally", true).into_lines(f.config()));
    let e = cmd_market_op(&mut f, &list()).unwrap_err();
    let r = e.downcast_ref::<Refused>().unwrap();
    assert_eq!(r.status(), 409);
    assert_eq!(*r.message(), LOCAL_ONLY_NOT_SOLD);
    assert!(
        f.market_ops().is_empty(),
        "the refused listing left the box"
    );
    // Buying is the owner's own and still goes out.
    f.market_routes_mut().insert(
        "POST /market/orders".to_string(),
        (200, r#"{"id":"ord_1"}"#.to_string()),
    );
    cmd_market_op(
        &mut f,
        &Op::Order {
            listing_id: "lst_1".to_string(),
            quantity: 1,
        },
    )
    .unwrap();
    // With the mesh shared too, the mesh's room is for sale again.
    f.set_config(Patch::new("sharingMyStorage", true).into_lines(f.config()));
    f.market_routes_mut().insert(
        "POST /market/listings".to_string(),
        (200, r#"{"id":"lst_2"}"#.to_string()),
    );
    cmd_market_op(&mut f, &list()).unwrap();
}
