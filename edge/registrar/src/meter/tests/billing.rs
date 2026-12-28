use super::*;

#[test]
fn billing_splits_by_share_and_adds_up_exactly() {
    let (mut state, id) = open(1_000_000);
    bill(&mut state, &id, 1_000_001, 10, 20);
    let parts: Vec<u64> = state.meters[&id]
        .taps
        .iter()
        .map(|t| state.taps[t].accrued_e6)
        .collect();
    assert_eq!(parts.iter().sum::<u64>(), 1_000_001);
    assert_eq!(parts[0], 500_000);
    assert_eq!(state.meters[&id].tokens_out, 20);
    assert_eq!(state.meters[&id].requests, 1);
}

#[test]
fn a_request_may_cost_no_more_than_the_wallet_holds() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(100_000_000);
    let poor = WalletView {
        balance: 10,
        asked: 0,
        not_before: 0,
    };
    let room = headroom(&state, &id, &poor, now + hour).unwrap();
    assert_eq!(room, 10 * E6);
    bill(&mut state, &id, room, 1, 1);
    assert_eq!(
        headroom(&state, &id, &poor, now + hour),
        Err(Refusal::Balance)
    );
    // An ask to withdraw takes the money out of reach at once.
    let asking = WalletView {
        balance: 1_000,
        asked: 1_000,
        not_before: now + NOTICE_SECS,
    };
    assert_eq!(
        headroom(&state, &id, &asking, now + hour),
        Err(Refusal::Balance)
    );
}

#[test]
fn a_request_may_cost_no_more_than_the_hour_allows() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    // A dollar an hour over three taps.
    let (mut state, id) = open(1_000_000);
    // Inside the clock margin nothing may be billed yet.
    assert_eq!(headroom(&state, &id, &rich(), now + 60), Err(Refusal::Rate));
    let room = headroom(&state, &id, &rich(), now + hour).unwrap();
    // About a dollar less the two minutes' margin.
    assert!(
        room > 960_000 * E6 / 1_000 && room <= 1_000_000 * E6,
        "{room}"
    );
    bill(&mut state, &id, room, 1, 1);
    assert_eq!(
        headroom(&state, &id, &rich(), now + hour),
        Err(Refusal::Rate)
    );
    // Time frees it up again.
    assert!(headroom(&state, &id, &rich(), now + 2 * hour).is_ok());
    // Never more than a week's worth, however long the tap was idle.
    let (state, id) = open(1_000_000);
    let year = headroom(&state, &id, &rich(), now + 365 * 24 * hour).unwrap();
    let week = headroom(&state, &id, &rich(), now + MAX_ACCRUAL_SECS).unwrap();
    assert_eq!(year, week);
}

#[test]
fn a_closed_or_ending_meter_serves_nothing() {
    let now = Clock::Now.secs();
    let hour = Clock::Hour.secs();
    let (mut state, id) = open(1_000_000);
    let first = state.meters[&id].taps[0].clone();
    closed(&mut state, &first, now + 10);
    assert_eq!(
        headroom(&state, &id, &rich(), now + hour),
        Err(Refusal::Closed)
    );
    assert_eq!(state.meters[&id].state, MeterState::Ending);
    let (mut state, id) = open(1_000_000);
    assert!(end(&mut state, &id, EndReason::Buyer));
    assert_eq!(
        headroom(&state, &id, &rich(), now + hour),
        Err(Refusal::Closed)
    );
    assert!(!end(&mut state, &id, EndReason::Buyer));
}

#[test]
fn earnings_are_per_seller() {
    let now = Clock::Now.secs();
    let (mut state, id) = open(1_000_000);
    bill(&mut state, &id, 4 * E6, 1, 1);
    let first = state.meters[&id].taps[0].clone();
    settled(&mut state, &first, 2, now + 60);
    assert_eq!(earned(&state, "box0"), (2, 0));
    assert_eq!(earned(&state, "box1"), (0, 1));
    assert_eq!(earned(&state, "nobody"), (0, 0));
}
