use super::*;

#[test]
fn offline_time_before_a_purchase_does_not_count_against_it() {
    let mut first = order("a", "s", 3_000);
    first.set_paid_at(Some(paid_amount() - 5 * day()));
    first.set_expires_at(Some(paid_amount() - 5 * day() + ENTITLEMENT_SECS));
    let mut state = state_of(vec![first]);
    offline_for(
        &mut state,
        paid_amount() - 5 * day(),
        paid_amount() - 5 * day() + day() - 600,
        600,
    );
    observe(
        &mut state,
        &online(&["s"]),
        paid_amount() - 3 * day(),
        true,
        600,
    );
    offline_for(
        &mut state,
        paid_amount() - 2 * day(),
        paid_amount() - 2 * day() + day() / 2,
        600,
    );
    observe(&mut state, &online(&["s"]), paid_amount(), true, 600);
    let offline = state.presence()["s"].offline;
    assert!(offline > day());
    // A second order paid now starts from what the first already saw.
    let mut second = order("b", "s", 3_000);
    second.set_offline_base(offline);
    state.orders_mut().insert("b".into(), second);
    assert_eq!(offline_in_slot(&state, &state.orders()["b"]), 0);
    let end = paid_amount() + day() / 2 + 3_600;
    offline_for(&mut state, paid_amount() + 60, end, 600);
    // The first has its two days in all; the second does not.
    let due = Refunds::refund_offline(&mut state, end, day());
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].0, "a");
}

#[test]
fn a_coin_or_solana_sale_is_not_watched_or_refunded() {
    let mut coin = order("c", "s", 3_000);
    coin.set_escrow(None);
    let mut state = state_of(vec![coin]);
    offline_for(&mut state, paid_amount(), paid_amount() + 3 * day(), 600);
    assert!(state.presence().is_empty());
    assert_eq!(
        Refunds::refund_offline(&mut state, paid_amount() + 3 * day(), day()).len(),
        0
    );
}
