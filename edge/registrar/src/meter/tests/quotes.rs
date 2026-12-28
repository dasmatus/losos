use super::*;

#[test]
fn shares_follow_the_memory_and_always_add_up() {
    assert_eq!(shares(&payees(&[2, 1, 1])), [500_000, 250_000, 250_000]);
    let odd = shares(&payees(&[1, 1, 1]));
    assert_eq!(odd.iter().sum::<u32>(), 1_000_000);
    assert_eq!(odd, [333_334, 333_333, 333_333]);
    assert_eq!(shares(&payees(&[7])), [1_000_000]);
}

#[test]
fn the_rates_together_allow_at_least_what_the_buyer_allowed() {
    let s = shares(&payees(&[3, 3, 3]));
    let total: u64 = s.iter().map(|&p| rate_for(1_000_000, p)).sum();
    assert!((1_000_000..1_000_003).contains(&total), "{total}");
    assert_eq!(rate_for(1, 1), 1);
}

#[test]
fn a_quote_needs_a_sane_limit_and_one_to_sixteen_boxes() {
    let mut state = Taps::default();
    let none: Vec<Payee> = Vec::new();
    assert!(quote(&mut state, &spec(&none, 1_000_000), ids()).is_err());
    let many = payees(&[1; 17]);
    assert!(quote(&mut state, &spec(&many, 1_000_000), ids()).is_err());
    let p = payees(&[1]);
    assert!(quote(&mut state, &spec(&p, MIN_SPEND_PER_HOUR - 1), ids()).is_err());
    assert!(quote(&mut state, &spec(&p, MAX_SPEND_PER_HOUR + 1), ids()).is_err());
    assert!(state.meters.is_empty() && state.taps.is_empty());
}

#[test]
fn a_buyer_cannot_pile_up_quotes() {
    let now = Clock::Now.secs();
    let mut state = Taps::default();
    let p = payees(&[1]);
    let mut ids = ids();
    for _ in 0..MAX_QUOTED_PER_BUYER {
        quote(&mut state, &spec(&p, 1_000_000), &mut ids).unwrap();
    }
    assert!(quote(&mut state, &spec(&p, 1_000_000), &mut ids).is_err());
    tidy(&mut state, now + QUOTE_SECS);
    assert!(state.meters.values().all(|m| m.state == MeterState::Lapsed));
    quote(&mut state, &spec(&p, 1_000_000), &mut ids).unwrap();
}

#[test]
fn confirm_wants_every_tap_as_quoted_from_one_wallet() {
    let now = Clock::Now.secs();
    let p = payees(&[2, 1]);
    let mut state = Taps::default();
    let id = quote(&mut state, &spec(&p, 1_000_000), ids()).unwrap();
    let good = chain_of(&state, &id, 7);
    let wallet = |_: &[u8; 32]| "0xw".to_string();

    let mut missing = good.clone();
    missing.pop_first();
    assert!(confirm(&mut state, &id, &missing, key_of, wallet, now).is_err());

    let mut other_seller = good.clone();
    other_seller.values_mut().next().unwrap().seller = [9; 32];
    assert!(confirm(&mut state, &id, &other_seller, key_of, wallet, now).is_err());

    let mut cheap = good.clone();
    cheap.values_mut().next().unwrap().fee_bps = 0;
    assert!(confirm(&mut state, &id, &cheap, key_of, wallet, now).is_err());

    let mut fast = good.clone();
    fast.values_mut().next().unwrap().rate += 1;
    assert!(confirm(&mut state, &id, &fast, key_of, wallet, now).is_err());

    let mut two = good.clone();
    two.values_mut().next().unwrap().buyer = [8; 32];
    assert!(confirm(&mut state, &id, &two, key_of, wallet, now).is_err());

    let mut shut = good.clone();
    shut.values_mut().next().unwrap().closed_at = Some(now);
    assert!(confirm(&mut state, &id, &shut, key_of, wallet, now).is_err());

    assert_eq!(state.meters[&id].state, MeterState::Quoted);
    confirm(&mut state, &id, &good, key_of, wallet, now).unwrap();
    assert_eq!(state.meters[&id].state, MeterState::Open);
    assert_eq!(state.meters[&id].wallet.as_deref(), Some("0xw"));
    // Again is fine; a lapsed quote is not.
    confirm(&mut state, &id, &good, key_of, wallet, now).unwrap();
    let id2 = quote(&mut state, &spec(&p, 1_000_000), |p: &str| {
        Some(format!("{p}_x"))
    })
    .unwrap();
    tidy(&mut state, now + QUOTE_SECS);
    let late = chain_of(&state, &id2, 7);
    assert!(confirm(&mut state, &id2, &late, key_of, wallet, now).is_err());
}
