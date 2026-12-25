use super::*;

#[tokio::test]
async fn a_box_that_leaves_ends_its_buyers_meters_after_the_grace() {
    let mut w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    w.ask(&meter, "hello", 10).await.unwrap();
    let gone = w.lenders_mut().remove(0);
    w.heads().set(|s| s.set_healthy(false));
    w.groups_pass().await;
    // Inside the grace (a nightly reboot) the meter stays open, but
    // nothing is served while the head is down.
    assert_eq!(w.taps().await.meters()[&meter].state(), MeterState::Open);
    assert!(matches!(
        w.ask(&meter, "hi", 5).await,
        Err(MarketError::Unavailable(_))
    ));
    w.lenders_mut().insert(0, gone.clone());
    w.heads().set(|s| s.set_healthy(true));
    w.groups_pass().await; // started again
    w.groups_pass().await; // answers
    w.ask(&meter, "hi", 5).await.unwrap();
    // Gone for longer than the grace: the group breaks.
    w.lenders_mut().remove(0);
    w.groups_pass().await;
    w.later(crate::inference::GRACE_SECS).await;
    w.groups_pass().await;
    let t = w.taps().await;
    assert_eq!(t.meters()[&meter].state(), MeterState::Ending);
    assert_eq!(t.meters()[&meter].reason(), Some(EndReason::GroupLeft));
    assert!(!w.heads().stopped().lock().unwrap().is_empty());
    // What it served is still paid when the taps close.
    for _ in 0..3 {
        w.market().taps_pass().await;
        w.later(30).await;
    }
    assert_eq!(w.taps().await.meters()[&meter].state(), MeterState::Ended);
    assert!(w.chain().paid(key(&seller_address(0))) > 0);
    // A new quote picks other boxes: the one that left is not lending.
    w.lenders_mut().push(("seller-2".into(), 20002, 8192));
    let q = w.quote(1_000_000).await.unwrap();
    assert!(q.taps.iter().all(|t| t.seller != seller_address(0)));
}

#[tokio::test]
async fn a_wallet_that_closes_a_tap_itself_stops_being_served() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    w.ask(&meter, "hello", 10).await.unwrap();
    let first = w.taps().await.meters()[&meter].taps()[0].clone();
    w.later(hour()).await;
    w.chain().buyer_close(&first);
    w.market().taps_pass().await;
    let t = w.taps().await;
    assert_eq!(t.meters()[&meter].state(), MeterState::Ending);
    assert_eq!(t.meters()[&meter].reason(), Some(EndReason::TapClosed));
    assert!(w.ask(&meter, "more", 5).await.is_err());
    for _ in 0..3 {
        w.later(30).await;
        w.market().taps_pass().await;
    }
    assert_eq!(w.taps().await.meters()[&meter].state(), MeterState::Ended);
    assert!(w.chain().refused().lock().unwrap().is_empty());
}

#[tokio::test]
async fn not_enough_memory_means_no_quote() {
    let mut w = world().await;
    w.lenders_mut().truncate(1);
    assert!(matches!(
        w.quote(1_000_000).await,
        Err(MarketError::Unavailable(_))
    ));
    // A box with no payout address for the network is not picked.
    let w = world().await;
    w.market()
        .state
        .lock()
        .await
        .state
        .sellers
        .get_mut("seller-1")
        .unwrap()
        .payout = None;
    assert!(matches!(
        w.quote(1_000_000).await,
        Err(MarketError::Unavailable(_))
    ));
}

#[tokio::test]
async fn a_buyer_runs_a_model_once_and_cannot_pile_up_quotes() {
    let w = world().await;
    let meter = w.open(1_000_000, 5_000_000).await;
    assert!(matches!(
        w.quote(1_000_000).await,
        Err(MarketError::Conflict(_))
    ));
    w.market().tap_stop(buyer(), &meter, None).await.unwrap();
    for _ in 0..meter::MAX_QUOTED_PER_BUYER {
        w.quote(1_000_000).await.unwrap();
    }
    assert!(w.quote(1_000_000).await.is_err());
}
