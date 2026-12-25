use super::*;

#[test]
fn four_percent_cut_rounds_half_up() {
    assert_eq!(fee_for(1000, 400), 40);
    assert_eq!(fee_for(50, 400), 2);
    assert_eq!(fee_for(112, 400), 4); // 4.48
    assert_eq!(fee_for(113, 400), 5); // 4.52
    assert_eq!(fee_for(0, 400), 0);
}

#[test]
fn fee_never_exceeds_the_charge_and_never_overflows() {
    assert!(fee_for(u64::MAX, 400) < u64::MAX / 20);
    assert!(fee_for(100, 50_000) <= 100);
}

#[test]
fn quote_splits_the_amount_exactly() {
    let q = quote(250, 8, DEFAULT_FEE_BPS).unwrap();
    assert_eq!(q.amount, 2000);
    assert_eq!(q.fee, 80);
    assert_eq!(q.seller_net, 1920);
    assert_eq!(q.fee + q.seller_net, q.amount);
}

#[test]
fn quote_enforces_every_bound() {
    assert!(quote(0, 1, 400).is_err());
    assert!(quote(MAX_UNIT_PRICE_MINOR + 1, 1, 400).is_err());
    assert!(quote(100, 0, 400).is_err());
    assert!(quote(100, MAX_QUANTITY + 1, 400).is_err());
    assert!(quote(10, 4, 400).is_err(), "below the minimum charge");
    assert!(quote(10, 5, 400).is_ok(), "exactly the minimum");
}

#[test]
fn capacity_counts_paid_and_pending_until_the_hold_runs_out() {
    let mut state = MarketState::default();
    let now = 1_000_000;
    for o in [
        order("paid", OrderStatus::Paid, 3, 0),
        order("live", OrderStatus::Pending, 2, now - 60),
        order("late", OrderStatus::Pending, 7, now - USDC_HOLD_SECS + 1),
        order("lapsed", OrderStatus::Pending, 4, now - USDC_HOLD_SECS),
        order("expired", OrderStatus::Expired, 5, now - 60),
    ] {
        state.orders.insert(o.id.clone(), o);
    }
    assert_eq!(reserved(&state, "lst_1", now), 12);
    assert_eq!(reserved(&state, "other", now), 0);
}

#[test]
fn a_stale_pending_order_is_recorded_as_expired_and_old_ones_are_dropped() {
    let hold = USDC_HOLD_SECS;
    let now = EXPIRED_RETENTION_SECS + hold + 10;
    let mut st = state_of(vec![
        order("fresh", OrderStatus::Pending, 1, now - 60),
        order("stale", OrderStatus::Pending, 2, now - hold),
        order("paid", OrderStatus::Paid, 3, 0),
        order("ancient", OrderStatus::Expired, 4, 0),
    ]);
    let (expired, pruned) = expire_stale(&mut st, now);
    assert_eq!(expired, vec!["stale".to_string()]);
    assert_eq!(pruned, 1);
    assert_eq!(st.orders["stale"].status, OrderStatus::Expired);
    assert_eq!(st.orders["fresh"].status, OrderStatus::Pending);
    assert_eq!(st.orders["paid"].status, OrderStatus::Paid);
    assert!(!st.orders.contains_key("ancient"));
    // A second pass has nothing left to do, so nothing is rewritten.
    assert_eq!(expire_stale(&mut st, now), (vec![], 0));
}
