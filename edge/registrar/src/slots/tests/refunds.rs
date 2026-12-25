use super::*;

#[test]
fn a_paid_slot_locks_its_listing_until_it_ends() {
    let state = state_of(vec![order("a", "s", 1_000)]);
    assert_eq!(
        locked_until(&state, "lst_1", paid_amount() + 1),
        Some(paid_amount() + ENTITLEMENT_SECS)
    );
    assert_eq!(locked_until(&state, "lst_2", paid_amount() + 1), None);
    assert_eq!(
        locked_until(&state, "lst_1", paid_amount() + ENTITLEMENT_SECS),
        None
    );
    // An unpaid or expired order locks nothing.
    let mut pending = order("p", "s", 1_000);
    pending.set_status(OrderStatus::Pending);
    let mut expired = order("e", "s", 1_000);
    expired.set_status(OrderStatus::Expired);
    let state = state_of(vec![pending, expired]);
    assert_eq!(locked_until(&state, "lst_1", paid_amount() + 1), None);
}

#[test]
fn a_coin_sale_locks_its_listing_though_nothing_is_held() {
    let mut coin = order("c", "s", 1_000);
    coin.set_escrow(None);
    let state = state_of(vec![coin]);
    assert!(locked_until(&state, "lst_1", paid_amount() + 1).is_some());
    assert!(watched(&state, paid_amount() + 1).is_empty());
}

#[test]
fn only_offline_time_the_edge_watched_counts() {
    let mut state = state_of(vec![order("a", "s", 1_000)]);
    observe(&mut state, &online(&["s"]), paid_amount(), true, 600);
    // Offline for ten minutes in 60 s passes.
    offline_for(&mut state, paid_amount() + 60, paid_amount() + 600, 60);
    assert_eq!(state.presence()["s"].streak, 600);
    // The edge was down for a week: none of it counts.
    observe(
        &mut state,
        &online(&[]),
        paid_amount() + 7 * day(),
        true,
        600,
    );
    assert_eq!(state.presence()["s"].streak, 600);
    // Nor does a pass while it was shedding heartbeats.
    observe(
        &mut state,
        &online(&[]),
        paid_amount() + 7 * day() + 60,
        false,
        600,
    );
    assert_eq!(state.presence()["s"].streak, 600);
    // Back online resets the streak and keeps the total.
    let seen = observe(
        &mut state,
        &online(&["s"]),
        paid_amount() + 7 * day() + 120,
        true,
        600,
    );
    assert!(seen.turned);
    assert_eq!(state.presence()["s"].streak, 0);
    assert_eq!(state.presence()["s"].offline, 600);
}

#[test]
fn a_day_offline_refunds_the_share_not_delivered() {
    let mut state = state_of(vec![order("a", "s", 3_000)]);
    observe(&mut state, &online(&["s"]), paid_amount(), true, 600);
    // Ten days in, the box goes away for a day.
    let gone = paid_amount() + 10 * day();
    observe(&mut state, &online(&["s"]), gone, true, 600);
    offline_for(&mut state, gone + 300, gone + day() - 300, 300);
    assert_eq!(
        Refunds::refund_offline(&mut state, gone + day() - 300, day()).len(),
        0
    );
    observe(&mut state, &online(&[]), gone + day(), true, 600);
    let now = gone + day();
    let due = Refunds::refund_offline(&mut state, now, day());
    // 30 days paid for, 10 delivered: 20 back, rounded up.
    assert_eq!(due, [("a".to_string(), 2_000)]);
    let o = &state.orders()["a"];
    let e = o.escrow().as_ref().unwrap();
    assert_eq!(e.step(), EscrowStep::Split);
    assert_eq!(e.refund(), Some(2_000));
    assert_eq!(e.reason(), Some(RefundReason::SellerOffline));
    assert_eq!(o.expires_at(), Some(now));
    // Once.
    assert_eq!(
        Refunds::refund_offline(&mut state, now + 60, day()).len(),
        0
    );
    assert!(locked_until(&state, "lst_1", now + 60).is_none());
}

#[test]
fn a_box_offline_from_the_start_refunds_everything() {
    let mut state = state_of(vec![order("a", "s", 3_000)]);
    offline_for(&mut state, paid_amount(), paid_amount() + day(), 600);
    assert_eq!(
        Refunds::refund_offline(&mut state, paid_amount() + day(), day()),
        [("a".to_string(), 3_000)]
    );
    let c = state.orders()["a"].escrow().as_ref().unwrap();
    assert_eq!(c.step(), EscrowStep::Refund);
    assert_eq!(c.refund(), None);
}

#[test]
fn a_box_that_blinks_back_once_a_day_is_refunded_too() {
    // Online for one pass a day, offline the rest: never a day in a row.
    let mut state = state_of(vec![order("a", "s", 3_000)]);
    let mut t = paid_amount();
    let mut refunded = Vec::new();
    while refunded.is_empty() && t < paid_amount() + ENTITLEMENT_SECS {
        let up = (t - paid_amount()).is_multiple_of(day());
        observe(
            &mut state,
            &online(if up { &["s"] } else { &[] }),
            t,
            true,
            600,
        );
        refunded = Refunds::refund_offline(&mut state, t, day());
        t += 600;
    }
    assert!(state.presence().get("s").is_none_or(|p| p.streak < day()));
    // Two days of offline time in all, a little more than two days in.
    let (id, refund) = &refunded[0];
    assert_eq!(id, "a");
    assert!(t - paid_amount() < 3 * day(), "{}", t - paid_amount());
    // Everything after it went away, and the time it was away before.
    assert!(*refund > 2_700 && *refund < 3_000, "{refund}");
}

#[test]
fn the_nightly_reboot_never_refunds_anyone() {
    // Ten minutes offline every night for the whole month.
    let mut state = state_of(vec![order("a", "s", 3_000)]);
    let mut t = paid_amount();
    while t < paid_amount() + ENTITLEMENT_SECS {
        let rebooting = (t - paid_amount()) % day() < 600;
        observe(
            &mut state,
            &online(if rebooting { &[] } else { &["s"] }),
            t,
            true,
            600,
        );
        assert!(
            Refunds::refund_offline(&mut state, t, day()).is_empty(),
            "at {}",
            t - paid_amount()
        );
        t += 60;
    }
    assert!(state.presence()["s"].offline < 2 * day());
}
