use super::*;

#[test]
fn settles_wait_for_a_dollar_or_a_day_and_never_exceed_the_cap() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(10_000_000);
    let views = BTreeMap::from([("0xwallet".to_string(), rich())]);
    let at = now + hour;
    bill(&mut state, &id, 900_000 * E6, 1, 1);
    assert_eq!(
        MeterDue::due(
            &state,
            at,
            "base",
            EVM_SETTLE_EVERY_SECS,
            EVM_SETTLE_AT,
            &views
        )
        .len(),
        0
    );
    bill(&mut state, &id, 300_000 * E6, 1, 1);
    // The first tap has half of 1.2 dollars; the others a quarter each.
    let d = MeterDue::due(
        &state,
        at,
        "base",
        EVM_SETTLE_EVERY_SECS,
        EVM_SETTLE_AT,
        &views,
    );
    assert!(d.is_empty(), "{d:?}");
    let d = MeterDue::due(
        &state,
        now + EVM_SETTLE_EVERY_SECS,
        "base",
        EVM_SETTLE_EVERY_SECS,
        EVM_SETTLE_AT,
        &views,
    );
    assert_eq!(d.iter().map(|d| d.amount).sum::<u64>(), 1_200_000);
    // Another network's cadence does not touch it.
    assert_eq!(
        MeterDue::due(&state, now + 30 * hour, "solana", 1, 0, &views).len(),
        0
    );
    // Over the cap (one second after the tap opened), only the cap.
    let d = MeterDue::due(&state, now + 1, "base", 0, 0, &views);
    assert!(d.iter().all(|d| d.amount <= 10_000_000 / 3600 + 1), "{d:?}");
}

#[test]
fn settles_never_bill_past_the_balance() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(10_000_000);
    bill(&mut state, &id, 6_000_000 * E6, 1, 1);
    let views = BTreeMap::from([(
        "0xwallet".to_string(),
        WalletView {
            balance: 2_000_000,
            asked: 0,
            not_before: 0,
        },
    )]);
    let d = MeterDue::due(&state, now + 2 * hour, "base", 0, 0, &views);
    assert_eq!(d.iter().map(|d| d.amount).sum::<u64>(), 2_000_000);
}

#[test]
fn an_ask_to_withdraw_or_a_close_settles_at_once() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(10_000_000);
    bill(&mut state, &id, 3 * E6, 1, 1);
    let quiet = BTreeMap::from([("0xwallet".to_string(), rich())]);
    let at = now + hour;
    assert_eq!(
        MeterDue::due(
            &state,
            at,
            "base",
            EVM_SETTLE_EVERY_SECS,
            EVM_SETTLE_AT,
            &quiet
        )
        .len(),
        0
    );
    let asking = BTreeMap::from([("0xwallet".to_string(), WalletView { asked: 1, ..rich() })]);
    assert_ne!(
        MeterDue::due(
            &state,
            at,
            "base",
            EVM_SETTLE_EVERY_SECS,
            EVM_SETTLE_AT,
            &asking
        )
        .len(),
        0
    );
    end(&mut state, &id, EndReason::Buyer);
    assert_ne!(
        MeterDue::due(
            &state,
            at,
            "base",
            EVM_SETTLE_EVERY_SECS,
            EVM_SETTLE_AT,
            &quiet
        )
        .len(),
        0
    );
    assert_eq!(to_close(&state, "base").len(), 3);
}

#[test]
fn a_closed_tap_is_billed_only_up_to_its_close() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(3_600_000);
    let first = state.meters[&id].taps[0].clone();
    bill(&mut state, &id, 10_000_000 * E6, 1, 1);
    closed(&mut state, &first, now + 100);
    let views = BTreeMap::from([("0xwallet".to_string(), rich())]);
    let d = MeterDue::due(&state, now + 10 * hour, "base", 0, 0, &views);
    let mine = d.iter().find(|d| d.tap == first).unwrap();
    // Half the dollar-per-second rate (its share), for 100 seconds.
    assert_eq!(mine.amount, state.taps[&first].rate * 100 / 3600);
    settled(&mut state, &first, mine.amount, now + 100);
    assert!(state.taps[&first].done);
    // What it could not bill is not billed later.
    assert!(MeterDue::due(&state, now + 20 * hour, "base", 0, 0, &views)
        .iter()
        .all(|d| d.tap != first));
}

#[test]
fn a_settle_in_flight_counts_as_landed_for_the_cap() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(3_600_000);
    let first = state.meters[&id].taps[0].clone();
    bill(&mut state, &id, 2_000_000 * E6, 1, 1);
    let before = tap_room(&state.taps[&first], now + hour);
    state.taps.get_mut(&first).unwrap().settle = Some(Sent {
        amount: 1_000_000,
        tx: "0x1".into(),
        at: now + hour,
    });
    // Billing time restarts at the send, and the sent part is not owed.
    let after = tap_room(&state.taps[&first], now + hour + 600);
    assert!(after < before);
    settled(&mut state, &first, 1_000_000, now + hour + 5);
    assert_eq!(state.taps[&first].accrued_e6, 0);
    assert_eq!(state.taps[&first].paid, 1_000_000);
    assert_eq!(state.taps[&first].settled_at, now + hour + 5);
}

#[test]
fn an_ending_meter_ends_once_every_tap_is_done() {
    let now = Clock::Now.secs();
    let (mut state, id) = open(1_000_000);
    end(&mut state, &id, EndReason::GroupLeft);
    let taps = state.meters[&id].taps.clone();
    for t in &taps {
        closed(&mut state, t, now + 50);
    }
    // Nothing owed: done at once.
    assert_eq!(tidy(&mut state, now + 60), std::slice::from_ref(&id));
    assert_eq!(state.meters[&id].state, MeterState::Ended);
    assert!(!group_in_use(&state, "grp_1"));
}
