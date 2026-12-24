use serde_json::json;

use super::super::{available, delivered, lapsed_vms, EscrowStep, Listing, MarketState, Order};
use crate::machines::Place;
use crate::slots::{refund_undelivered, UNDELIVERED_SECS};

/// A paid machine order in escrow, as an edge that ran machines on
/// Kubernetes wrote it: created, and no word of any place.
fn from_an_older_edge() -> Order {
    serde_json::from_value(json!({
        "id": "ord_0123456789abcdef", "listing_id": "lst_1",
        "buyer": "buyer", "seller": "seller", "kind": "vm",
        "quantity": 1, "unit_price": 1000, "amount": 1000, "fee": 20,
        "currency": "usd", "status": "paid", "created_at": 1000,
        "paid_at": 1000, "expires_at": 1000 + 30 * 86_400,
        "vm": {
            "image": "debian-13", "name": "mail", "created": true,
            "service_ip": "10.43.0.9",
        },
        "escrow": { "network": "base", "deposit": 1, "step": "held" },
    }))
    .expect("an older ledger still reads")
}

fn refunds(order: Order) -> (usize, EscrowStep) {
    let id = order.id.clone();
    let mut state = MarketState::default();
    state.orders.insert(id.clone(), order);
    let refunded = refund_undelivered(&mut state, 1000 + UNDELIVERED_SECS).len();
    let escrow = state.orders[&id].escrow.as_ref().expect("held in escrow");
    (refunded, escrow.step)
}

#[test]
fn a_machine_an_older_edge_ran_is_paid_back_not_released() {
    let order = from_an_older_edge();
    assert!(!delivered(&order));
    assert_eq!(refunds(order), (1, EscrowStep::Refund));
}

#[test]
fn once_it_ran_on_the_swarm_it_counts_as_delivered() {
    let mut order = from_an_older_edge();
    let vm = order.vm.as_mut().expect("a machine order");
    vm.places = vec![Place {
        slot: 0,
        edge_port: 24000,
    }];
    // Its services exist, and the guest may never start.
    assert!(!delivered(&order));
    assert_eq!(refunds(order.clone()), (1, EscrowStep::Refund));
    order.vm.as_mut().expect("a machine order").ran = true;
    assert!(delivered(&order));
    assert_eq!(refunds(order), (0, EscrowStep::Held));
}

#[test]
fn a_half_made_order_is_switched_off_and_keeps_its_place_until_then() {
    let mut order = from_an_older_edge();
    let vm = order.vm.as_mut().expect("a machine order");
    // Its place is written down, and making a replica failed.
    vm.created = false;
    vm.places = vec![Place {
        slot: 0,
        edge_port: 24000,
    }];
    let (id, lapse) = (order.id.clone(), order.expires_at.expect("an end") + 1);
    let mut state = MarketState::default();
    state.orders.insert(id.clone(), order);
    assert_eq!(lapsed_vms(&state, lapse), [(id.clone(), 1)]);
    assert_eq!(available(&state, &offer("lst_1", "vm"), lapse), 15);

    let order = state.orders.get_mut(&id).expect("the order");
    order.vm.as_mut().expect("a machine order").halted = true;
    assert_eq!(lapsed_vms(&state, lapse), []);
    assert_eq!(available(&state, &offer("lst_1", "vm"), lapse), 16);
}

/// An offer of all sixteen places of the seller's box.
fn offer(id: &str, kind: &str) -> Listing {
    serde_json::from_value(json!({
        "id": id, "seller": "seller", "kind": kind, "unit_price": 1000,
        "capacity": 16, "active": true, "created_at": 1000,
    }))
    .expect("a listing")
}

#[test]
fn every_offer_for_a_box_shares_its_sixteen_places() {
    let mut order = from_an_older_edge();
    order.quantity = 10;
    let mut state = MarketState::default();
    state.orders.insert(order.id.clone(), order);
    let left = |listing: &Listing| available(&state, listing, 2000);
    assert_eq!(left(&offer("lst_1", "vm")), 6);
    assert_eq!(left(&offer("lst_2", "vm")), 6);
    assert_eq!(left(&offer("lst_3", "storage")), 16);
    let mut elsewhere = offer("lst_4", "vm");
    elsewhere.seller = "neighbour".to_owned();
    assert_eq!(left(&elsewhere), 16);
}
