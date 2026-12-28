use std::collections::BTreeMap;

use super::{MarketState, Sharing};
use crate::window::ComputeWindow;

fn compute_order(id: &str, seller: &str, hours: u64, expires_at: u64) -> super::Order {
    serde_json::from_value(serde_json::json!({
        "id": id, "listing_id": "lst", "buyer": "buyer", "seller": seller,
        "kind": "compute", "quantity": hours, "unit_price": 1, "amount": hours,
        "fee": 0, "currency": "usd", "status": "paid", "created_at": 1,
        "paid_at": 1, "expires_at": expires_at
    }))
    .expect("an order")
}

fn sharing(sellers: &[&str]) -> Sharing {
    let windows: BTreeMap<String, ComputeWindow> = sellers
        .iter()
        .map(|seller| {
            let window = serde_json::from_value(serde_json::json!({
                "share_compute": true, "window_start": "00:00", "window_end": "00:00"
            }))
            .expect("a window");
            ((*seller).to_string(), window)
        })
        .collect();
    Sharing::from_windows(&windows)
}

fn state(orders: Vec<super::Order>) -> MarketState {
    let mut state = MarketState::default();
    for order in orders {
        state.orders.insert(order.id.clone(), order);
    }
    state
}

#[test]
fn no_paid_order_means_no_job() {
    let ledger = state(vec![]);
    assert!(ledger
        .compute_source("buyer", 1, &sharing(&["seller"]), 10)
        .is_none());
}

#[test]
fn a_job_draws_from_the_order_that_lapses_first() {
    let ledger = state(vec![
        compute_order("ord_late", "seller", 8, 1_000),
        compute_order("ord_soon", "seller", 8, 500),
    ]);
    let source = ledger.compute_source("buyer", 4, &sharing(&["seller"]), 10);
    assert_eq!(source.map(|order| order.id.as_str()), Some("ord_soon"));
}

#[test]
fn drawn_hours_are_not_drawn_twice() {
    let mut ledger = state(vec![compute_order("ord_a", "seller", 4, 1_000)]);
    ledger.compute_used.insert("ord_a".into(), 3);
    assert!(ledger
        .compute_source("buyer", 2, &sharing(&["seller"]), 10)
        .is_none());
    assert!(ledger
        .compute_source("buyer", 1, &sharing(&["seller"]), 10)
        .is_some());
}

#[test]
fn lapsed_orders_others_orders_and_idle_sellers_pay_nothing() {
    let ledger = state(vec![compute_order("ord_a", "seller", 4, 100)]);
    let shares = sharing(&["seller"]);
    assert!(ledger.compute_source("buyer", 1, &shares, 200).is_none());
    assert!(ledger.compute_source("someone", 1, &shares, 10).is_none());
    assert!(ledger
        .compute_source("buyer", 1, &sharing(&[]), 10)
        .is_none());
}
