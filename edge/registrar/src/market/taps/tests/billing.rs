use super::*;

#[tokio::test]
async fn a_request_is_billed_its_tokens_split_by_memory_and_settled_to_each_box() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    // The head spreads the layers by what each box lends.
    let (_, spec) = w.heads().started().lock().unwrap()[0].clone();
    assert_eq!(*spec.split(), [24576, 8192]);
    // "<s>" and 7 characters: 10 tokens in, 100 out.
    let a = w.ask(&meter, "a story", 100).await.unwrap();
    assert_eq!(a["tokensIn"], 10);
    assert_eq!(a["tokensOut"], 100);
    assert_eq!(
        a["costE6"],
        (10 * price_in() + 100 * price_out()).to_string()
    );
    let t = w.taps().await;
    let accrued: Vec<u64> = t.meters()[&meter]
        .taps()
        .iter()
        .map(|id| t.taps()[id].accrued_e6())
        .collect();
    assert_eq!(accrued.iter().sum::<u64>(), 210 * E6);
    assert_eq!(accrued, [157_500_000, 52_500_000]);
    // A day later the EVM pass settles each box's whole units.
    w.later(25 * hour()).await;
    w.market().taps_pass().await;
    w.later(60).await;
    w.market().taps_pass().await;
    assert!(
        w.chain().refused().lock().unwrap().is_empty(),
        "{:?}",
        w.chain().refused().lock().unwrap()
    );
    assert_eq!(w.chain().balance(wallet()), 5_000_000 - 209);
    // 4 % to the treasury, rounded down per tap.
    assert_eq!(w.chain().paid(key(&seller_address(1))), 157 - 6);
    assert_eq!(w.chain().paid(key(&seller_address(0))), 52 - 2);
    assert_eq!(w.chain().paid(treasury()), 8);
    let t = w.taps().await;
    let paid: u64 = t.taps().values().map(Tap::paid).sum();
    assert_eq!(paid, 209, "the half units stay owed, not lost");
    let (seller_paid, _) = meter::earned(&t, "seller-1");
    assert_eq!(seller_paid, 157);
}

#[tokio::test]
async fn stopping_closes_the_taps_and_settles_them_one_last_time() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    w.ask(&meter, "hello", 50).await.unwrap();
    w.later(hour()).await;
    assert_eq!(
        w.market().tap_stop(buyer(), &meter, None).await.unwrap(),
        MeterState::Ending
    );
    assert!(matches!(
        w.ask(&meter, "more", 5).await,
        Err(MarketError::Conflict(_))
    ));
    for _ in 0..3 {
        w.market().taps_pass().await;
        w.later(30).await;
    }
    let t = w.taps().await;
    assert_eq!(t.meters()[&meter].state(), MeterState::Ended);
    assert!(w
        .chain()
        .taps()
        .lock()
        .unwrap()
        .values()
        .all(|t| t.closed_at().is_some()));
    assert_eq!(w.chain().balance(wallet()), 5_000_000 - 108);
    assert!(w.chain().refused().lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_answer_running_when_the_buyer_stops_is_still_paid() {
    let w = Arc::new(world().await);
    let meter = w.open(1_000_000, 5_000_000).await;
    w.ask(&meter, "hello", 50).await.unwrap();
    w.later(hour()).await;
    w.heads()
        .set(|s| s.set_answer_delay(Duration::from_millis(600)));
    let (answer, ()) = tokio::join!(w.ask(&meter, "a long story", 50), async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        w.market().tap_stop(buyer(), &meter, None).await.unwrap();
        // The settle pass runs under the answer and must leave its taps.
        for _ in 0..3 {
            w.market().taps_pass().await;
            w.later(30).await;
        }
    });
    answer.unwrap();
    for _ in 0..4 {
        w.market().taps_pass().await;
        w.later(30).await;
    }
    let t = w.taps().await;
    assert_eq!(t.meters()[&meter].requests(), 2);
    assert_eq!(t.meters()[&meter].state(), MeterState::Ended);
    for id in t.meters()[&meter].taps() {
        let tap = &t.taps()[id];
        assert!(
            tap.accrued_e6()
                .saturating_sub(tap.paid().saturating_mul(E6))
                < E6,
            "tap {id} left {} unpaid",
            tap.accrued_e6() - tap.paid() * E6
        );
    }
    let paid: u64 = t.taps().values().map(Tap::paid).sum();
    assert!(paid > 108, "{paid}");
    assert_eq!(w.chain().balance(wallet()), 5_000_000 - paid);
    assert!(w.chain().refused().lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_wallet_must_open_every_tap_as_quoted() {
    type Tweak<'a> = &'a dyn Fn(usize, &mut ChainTap);
    let w = world().await;
    w.chain().top_up(wallet(), 1_000_000);
    // A lower rate, another payee, a missing tap, two wallets.
    let cases: [Tweak; 3] = [
        &|_, t| *t.rate_mut() -= 1,
        &|n, t| {
            if n == 0 {
                t.set_seller(key(thief()));
            }
        },
        &|n, t| {
            if n == 1 {
                t.set_buyer(key(thief()));
            }
        },
    ];
    for tweak in cases {
        let q = w.quote(1_000_000).await.unwrap();
        w.chain().open(wallet(), &q, tweak);
        assert!(w
            .market()
            .tap_confirm(buyer(), &q.meter, wallet())
            .await
            .is_err());
        assert_eq!(
            w.taps().await.meters()[&q.meter].state(),
            MeterState::Quoted
        );
        w.market().tap_stop(buyer(), &q.meter, None).await.unwrap();
    }
    let q = w.quote(1_000_000).await.unwrap();
    w.chain().open(wallet(), &q, |_, _| {});
    w.chain()
        .taps()
        .lock()
        .unwrap()
        .remove(&(key(wallet()), q.taps[0].id.clone()));
    assert!(w
        .market()
        .tap_confirm(buyer(), &q.meter, wallet())
        .await
        .is_err());
    // Nobody else can confirm, stop or use the buyer's meter.
    assert!(matches!(
        w.market().tap_confirm("other", &q.meter, wallet()).await,
        Err(MarketError::NotFound)
    ));
    assert!(matches!(
        w.market().tap_stop("other", &q.meter, None).await,
        Err(MarketError::NotFound)
    ));
}
