use super::*;

#[test]
fn the_seller_is_paid_only_once_the_slot_is_over() {
    let mut state = state_of(vec![order("a", "s", 1_000), order("b", "s", 2_000)]);
    state
        .orders_mut()
        .get_mut("b")
        .unwrap()
        .set_expires_at(Some(paid_amount() + 40 * day()));
    let end = paid_amount() + ENTITLEMENT_SECS;
    assert_eq!(release_for(&mut state, "s", end - 1), (vec![], 0));
    assert_eq!(
        payout_view(&state, "s", end - 1),
        PayoutView {
            held: 960 + 1_920,
            ready: 0,
            paying: 0,
            next_at: Some(end),
            auto_after_secs: AUTO_PAYOUT_SECS,
        }
    );
    assert_eq!(payout_view(&state, "s", end).ready, 960);
    // Another seller cannot ask for this one's money.
    assert_eq!(release_for(&mut state, "t", end), (vec![], 0));
    assert_eq!(
        release_for(&mut state, "s", end),
        (vec!["a".to_string()], 960)
    );
    assert_eq!(step_of(&state.orders()["a"]), Some(EscrowStep::Release));
    assert_eq!(step_of(&state.orders()["b"]), Some(EscrowStep::Held));
    assert_eq!(payout_view(&state, "s", end).paying, 960);
    // Asking again releases nothing more.
    assert_eq!(release_for(&mut state, "s", end), (vec![], 0));
}

#[test]
fn nothing_undelivered_is_paid_out() {
    let mut o = order("a", "s", 1_000);
    o.set_kind(Kind::Storage);
    let mut state = state_of(vec![o]);
    let end = paid_amount() + ENTITLEMENT_SECS;
    assert!(!releasable(&state.orders()["a"], end));
    assert_eq!(release_due(&mut state, end + AUTO_PAYOUT_SECS).len(), 0);
    state
        .orders_mut()
        .get_mut("a")
        .unwrap()
        .set_storage(storage("a", "s", 1).storage());
    assert!(releasable(&state.orders()["a"], end));
}

#[test]
fn the_edge_pays_out_by_itself_a_day_after_the_slot() {
    let mut state = state_of(vec![order("a", "s", 1_000)]);
    let end = paid_amount() + ENTITLEMENT_SECS;
    assert_eq!(release_due(&mut state, end + AUTO_PAYOUT_SECS - 1).len(), 0);
    assert_eq!(release_due(&mut state, end + AUTO_PAYOUT_SECS), ["a"]);
    assert_eq!(release_due(&mut state, end + AUTO_PAYOUT_SECS).len(), 0);
}

#[test]
fn an_escrow_is_paid_out_before_the_buyer_could_take_it_back() {
    // Paid late, so the slot outlasts the deadline's margin.
    let mut o = order("a", "s", 1_000);
    o.set_created_at(paid_amount() - 3 * day());
    let mut state = state_of(vec![o]);
    let deadline = usdc_deadline(&state.orders()["a"]);
    assert!(deadline > paid_amount() + ENTITLEMENT_SECS - 3 * day());
    assert_eq!(
        release_due(&mut state, deadline - DEADLINE_MARGIN_SECS - 1).len(),
        0
    );
    assert_eq!(
        release_due(&mut state, deadline - DEADLINE_MARGIN_SECS),
        ["a"]
    );
}

#[test]
fn the_deadline_leaves_the_margin_after_a_slot_paid_on_time() {
    let o = order("a", "s", 1_000);
    let end = o.expires_at().unwrap();
    assert!(usdc_deadline(&o) >= end + AUTO_PAYOUT_SECS + DEADLINE_MARGIN_SECS);
    assert!(usdc_deadline(&o) - o.created_at() <= 35 * day());
}

#[test]
fn a_slot_never_set_up_goes_back_whole() {
    let mut o = order("a", "s", 1_000);
    o.set_kind(Kind::Storage);
    let mut state = state_of(vec![o, order("b", "s", 500)]);
    assert_eq!(
        refund_undelivered(&mut state, paid_amount() + UNDELIVERED_SECS - 1).len(),
        0
    );
    assert_eq!(
        refund_undelivered(&mut state, paid_amount() + UNDELIVERED_SECS),
        ["a"]
    );
    let e = state.orders()["a"].escrow().as_ref().unwrap();
    assert_eq!(e.step(), EscrowStep::Refund);
    assert_eq!(e.reason(), Some(RefundReason::NotDelivered));
    assert_eq!(step_of(&state.orders()["b"]), Some(EscrowStep::Held));
}

#[test]
fn refunds_are_rounded_up_and_bounded() {
    let o = order("a", "s", 1_000);
    let end = o.expires_at().unwrap();
    assert_eq!(refund_share(&o, 0, end), 0);
    assert_eq!(refund_share(&o, 0, end - 1), 1);
    assert_eq!(refund_share(&o, 0, paid_amount()), 1_000);
    assert_eq!(refund_share(&o, 40 * day(), end - day()), 1_000);
    assert_eq!(refund_share(&o, day(), end - day()), 67);
}

#[test]
fn a_split_pays_the_seller_the_kept_share_less_the_scaled_fee() {
    let o = order("a", "s", 1_000);
    assert_eq!(seller_net(&o), 960);
    assert_eq!(split_net(&o, 250), 750 - 30);
    assert_eq!(split_net(&o, 1_000), 0);
    assert_eq!(split_net(&o, 0), 960);
}
