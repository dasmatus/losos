use super::*;

#[tokio::test]
async fn nothing_is_served_past_the_balance_or_the_hourly_limit() {
    let w = world().await;
    let meter = w.open(1_000_000, 300).await;
    // 10 in and 200 out could cost 410 > 300.
    let err = w.ask(&meter, "a story", 200).await.unwrap_err();
    assert!(matches!(err, MarketError::PaymentRequired(_)), "{err:?}");
    assert_eq!(w.taps().await.meters()[&meter].requests(), 0);
    w.ask(&meter, "a story", 100).await.unwrap();
    // 210 used: 90 left, and 50 more answer tokens would need 110.
    assert!(matches!(
        w.ask(&meter, "a story", 50).await,
        Err(MarketError::PaymentRequired(_))
    ));
    // An ask to withdraw counts against what may be spent.
    w.chain().top_up(wallet(), 10_000);
    w.chain()
        .asks()
        .lock()
        .unwrap()
        .insert(key(wallet()), (10_000, now_secs() + meter::NOTICE_SECS));
    w.later(1).await;
    assert!(matches!(
        w.ask(&meter, "a story", 50).await,
        Err(MarketError::PaymentRequired(_))
    ));

    // The hourly limit: a cent an hour (10 000 base units), less the
    // two minutes of clock margin. The escrow opens a tap an hour into
    // its accrual, so the first hour's worth is there at once.
    let w = world().await;
    let meter = w.open(10_000, 5_000_000).await;
    // 5 tokens in and 3000 out: 6005.
    w.ask(&meter, "hi", 3000).await.unwrap();
    let err = w.ask(&meter, "hi", 3000).await.unwrap_err();
    assert!(matches!(err, MarketError::PaymentRequired(_)), "{err:?}");
    w.later(hour()).await;
    w.ask(&meter, "hi", 3000).await.unwrap();
    // Nothing billed ever passes what the escrow lets the edge settle.
    w.later(25 * hour()).await;
    w.market().taps_pass().await;
    w.later(60).await;
    w.market().taps_pass().await;
    assert!(
        w.chain().refused().lock().unwrap().is_empty(),
        "{:?}",
        w.chain().refused().lock().unwrap()
    );
    let paid: u64 = w.taps().await.taps().values().map(Tap::paid).sum();
    assert_eq!(w.chain().balance(wallet()), 5_000_000 - paid);
    // Whole units per tap; the fractions stay owed.
    assert!((2 * 6005 - 1..=2 * 6005).contains(&paid), "{paid}");
}

#[tokio::test]
async fn meters_on_one_wallet_cannot_spend_its_balance_twice() {
    let w = Arc::new(world().await);
    let first = w.open(1_000_000, 300).await;
    // A second box of the same buyer pays from the same wallet.
    let q = w
        .market()
        .tap_quote(
            w.inference(),
            w.lenders(),
            "buyer-two",
            "big",
            None,
            1_000_000,
        )
        .await
        .unwrap();
    w.chain().open(wallet(), &q, |_, _| {});
    w.market()
        .tap_confirm("buyer-two", &q.meter, wallet())
        .await
        .unwrap();
    w.groups_pass().await;
    w.heads().set(|s| s.set_delay(Duration::from_millis(300)));
    // Each could cost 210 of the 300: one runs, the other waits its turn.
    let ask_two = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        w.market()
            .tap_chat(
                w.inference(),
                "buyer-two",
                &q.meter,
                &json!({"messages": [{"role": "user", "content": "a story"}], "maxTokens": 100}),
            )
            .await
    };
    let (a, b) = tokio::join!(w.ask(&first, "a story", 100), ask_two);
    assert!(a.is_ok(), "{a:?}");
    assert!(matches!(b, Err(MarketError::PaymentRequired(_))), "{b:?}");
    let billed: u64 = w.taps().await.meters().values().map(Meter::billed_e6).sum();
    assert!(billed <= 300 * E6, "{billed}");
}

#[tokio::test]
async fn a_box_cannot_bill_for_more_tokens_than_were_asked_for() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    w.heads().set(|s| {
        s.set_tokens_out(Some(10_000));
        s.set_extra_in(1_000);
    });
    let a = w.ask(&meter, "a story", 20).await.unwrap();
    assert_eq!(a["tokensOut"], 20);
    assert_eq!(a["tokensIn"], 10);
    assert_eq!(w.taps().await.meters()[&meter].billed_e6(), (10 + 40) * E6);
}

#[tokio::test]
async fn a_failed_answer_is_not_billed() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    w.heads().set(|s| s.set_fail(true));
    assert!(matches!(
        w.ask(&meter, "hi", 20).await,
        Err(MarketError::Unavailable(_))
    ));
    let m = &w.taps().await.into_meters()[&meter];
    assert_eq!((m.requests(), m.billed_e6()), (0, 0));
}

#[tokio::test]
async fn one_request_at_a_time_per_meter() {
    let w = Arc::new(world().await);
    let meter = w.open(1_000_000, 5_000_000).await;
    w.heads().set(|s| s.set_delay(Duration::from_millis(300)));
    let (a, b) = tokio::join!(w.ask(&meter, "one", 5), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        w.ask(&meter, "two", 5).await
    });
    assert!(a.is_ok());
    assert!(matches!(b, Err(MarketError::Busy(_))));
    assert!(w.ask(&meter, "three", 5).await.is_ok());
}
