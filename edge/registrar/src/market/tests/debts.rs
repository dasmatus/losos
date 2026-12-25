use super::*;

fn owing(fees_owed: u64, owed_since: Option<u64>) -> CoinSeller {
    CoinSeller {
        fees_owed,
        owed_since,
        ..CoinSeller::default()
    }
}

fn usdc_order(id: &str, amount: u64, fee_offset: u64, created_at: u64) -> Order {
    let mut o = order(id, OrderStatus::Pending, 1, created_at);
    o.amount = amount;
    o.fee = fee_for(amount, DEFAULT_FEE_BPS);
    o.fee_offset = fee_offset;
    o
}

#[test]
fn a_usdc_sale_takes_what_is_owed_up_to_half_the_gross() {
    let now = 1_000;
    let mut state = MarketState::default();
    assert_eq!(fee_offset_for(&state, "s", 200, 8, now), 0);
    state.coin_sellers.insert("s".into(), owing(50, Some(now)));
    assert_eq!(fee_offset_for(&state, "s", 200, 8, now), 50);
    // The escrow refuses a fee over half the gross: 100 - 8.
    state
        .coin_sellers
        .insert("s".into(), owing(5_000, Some(now)));
    assert_eq!(fee_offset_for(&state, "s", 200, 8, now), 92);
    // A machine's fee is already half: nothing on top.
    assert_eq!(fee_offset_for(&state, "s", 200, 100, now), 0);
    // What rides on another order in flight is not taken twice.
    state.coin_sellers.insert("s".into(), owing(120, Some(now)));
    state
        .orders
        .insert("ord_a".into(), usdc_order("ord_a", 200, 92, now));
    assert_eq!(fee_offset_for(&state, "s", 200, 8, now), 28);
    // A lapsed order holds nothing back; a paid one awaiting release does.
    let late = now + USDC_HOLD_SECS + 1;
    assert_eq!(fee_offset_for(&state, "s", 200, 8, late), 92);
    let a = state.orders.get_mut("ord_a").unwrap();
    a.status = OrderStatus::Paid;
    a.escrow = Some(Escrow {
        network: "base".into(),
        deposit: 1,
        account: None,
        deadline: None,
        step: EscrowStep::Held,
        reason: None,
        refund: None,
        tx: None,
        sent_at: None,
        keys: None,
        approval: None,
    });
    // Held for its slot, then on its way: still riding on that order.
    for step in [EscrowStep::Held, EscrowStep::Release, EscrowStep::Split] {
        let a = state.orders.get_mut("ord_a").unwrap();
        a.escrow.as_mut().unwrap().step = step;
        assert_eq!(fee_offset_for(&state, "s", 200, 8, late), 28, "{step:?}");
    }
    // Refunded whole, nothing of it reached the treasury.
    let a = state.orders.get_mut("ord_a").unwrap();
    a.escrow.as_mut().unwrap().step = EscrowStep::Refunded;
    assert_eq!(fee_offset_for(&state, "s", 200, 8, late), 92);
}

#[test]
fn a_split_collects_the_offset_share_the_seller_kept() {
    let mut state = MarketState::default();
    state.coin_sellers.insert("s".into(), owing(90, Some(7)));
    state
        .orders
        .insert("ord_a".into(), usdc_order("ord_a", 300, 90, 1));
    // A third went back to the buyer: two thirds of the offset arrived.
    assert_eq!(collect_offset_share(&mut state, "ord_a", 100), 60);
    assert_eq!(state.coin_sellers["s"].fees_owed, 30);
    // Once only, and a whole refund collects nothing.
    assert_eq!(collect_offset_share(&mut state, "ord_a", 100), 0);
    state
        .orders
        .insert("ord_b".into(), usdc_order("ord_b", 300, 30, 1));
    assert_eq!(collect_offset_share(&mut state, "ord_b", 300), 0);
    assert_eq!(state.coin_sellers["s"].fees_owed, 30);
}

#[test]
fn an_offset_is_collected_once_and_what_is_left_over_is_credit() {
    let mut state = MarketState::default();
    state.coin_sellers.insert("s".into(), owing(50, Some(7)));
    state
        .orders
        .insert("ord_a".into(), usdc_order("ord_a", 200, 50, 0));
    state
        .orders
        .insert("ord_b".into(), usdc_order("ord_b", 200, 30, 0));
    assert_eq!(collect_offset(&mut state, "ord_a"), 50);
    assert_eq!(collect_offset(&mut state, "ord_a"), 0);
    let s = &state.coin_sellers["s"];
    assert_eq!((s.fees_owed, s.owed_since, s.fee_credit), (0, None, 0));
    // Settled meanwhile: the second offset becomes credit, and pays the
    // next coin fee before anything is owed again.
    assert_eq!(collect_offset(&mut state, "ord_b"), 30);
    let s = state.coin_sellers.get_mut("s").unwrap();
    assert_eq!((s.fees_owed, s.fee_credit), (0, 30));
    s.charge(20, 100);
    assert_eq!((s.fees_owed, s.owed_since, s.fee_credit), (0, None, 10));
    s.charge(25, 200);
    assert_eq!(
        (s.fees_owed, s.owed_since, s.fee_credit),
        (15, Some(200), 0)
    );
    // A later fee does not restart the clock.
    s.charge(5, 300);
    assert_eq!((s.fees_owed, s.owed_since), (20, Some(200)));
}

#[test]
fn coins_stop_over_the_limit_or_after_thirty_days_owed() {
    let now = 100 * 24 * 3600;
    assert!(!owing(0, None).coins_paused(1_000, now));
    assert!(!owing(1_000, Some(now)).coins_paused(1_000, now));
    assert!(owing(1_001, Some(now)).coins_paused(1_000, now));
    let month = Some(now - COIN_FEE_GRACE_SECS);
    assert!(owing(1, month).coins_paused(1_000, now));
    assert!(!owing(1, Some(now - COIN_FEE_GRACE_SECS + 1)).coins_paused(1_000, now));
    // Paid off, the clock stops; a direct payment counts no surplus.
    let mut s = owing(300, month);
    assert_eq!(s.settle(500, false), 300);
    assert_eq!((s.fees_owed, s.owed_since, s.fee_credit), (0, None, 0));
    assert!(!s.coins_paused(1_000, now));
}

#[test]
fn an_old_ledger_loads_and_its_debts_start_counting_when_read() {
    let old = serde_json::json!({
        "coin_sellers": { "s": { "keys": {}, "fees_owed": 40 }, "t": { "fees_owed": 0 } },
        "orders": { "ord_1": {
            "id": "ord_1", "listing_id": "lst_1", "buyer": "b", "seller": "s",
            "kind": "storage", "quantity": 1, "unit_price": 100, "amount": 100,
            "fee": 4, "currency": "usd", "status": "paid", "session_id": null,
            "created_at": 1, "paid_at": 2,
        }},
    });
    let mut state: MarketState = serde_json::from_value(old).unwrap();
    assert_eq!(state.orders["ord_1"].fee_offset, 0);
    assert!(state.fee_payments.is_empty());
    stamp_debts(&mut state, 500);
    assert_eq!(state.coin_sellers["s"].owed_since, Some(500));
    assert_eq!(state.coin_sellers["t"].owed_since, None);
    stamp_debts(&mut state, 900);
    assert_eq!(state.coin_sellers["s"].owed_since, Some(500));
    // The view's share for the seller is net of both.
    let mut o = usdc_order("ord_2", 200, 50, 0);
    o.status = OrderStatus::Paid;
    let view = OrderView::of(&o, 0, None, None);
    assert_eq!((view.fee, view.fee_offset, view.seller_net), (8, 50, 142));
}
