use super::*;

#[tokio::test]
async fn a_quote_the_wallet_opened_in_part_is_closed_and_its_wallet_kept() {
    let w = world().await;
    w.chain().top_up(wallet(), 1_000_000);
    let q = w.quote(1_000_000).await.unwrap();
    assert!(q.taps.len() > 1, "{q:?}");
    // The top-up and the first batch landed; the wallet refused the rest.
    w.chain().open(wallet(), &q, |_, _| {});
    for t in &q.taps[1..] {
        w.chain()
            .taps()
            .lock()
            .unwrap()
            .remove(&(key(wallet()), t.id.clone()));
    }
    assert!(matches!(
        w.market()
            .tap_stop(buyer(), &q.meter, Some("not-a-wallet"))
            .await,
        Err(MarketError::Invalid(_))
    ));
    assert_eq!(
        w.market()
            .tap_stop(buyer(), &q.meter, Some(wallet()))
            .await
            .unwrap(),
        MeterState::Ending
    );
    let t = w.taps().await;
    assert_eq!(t.meters()[&q.meter].wallet().as_deref(), Some(wallet()));
    assert!(t.taps()[&q.taps[0].id].opened());
    assert!(q.taps[1..].iter().all(|x| t.taps()[&x.id].done()));
    for _ in 0..3 {
        w.market().taps_pass().await;
        w.later(30).await;
    }
    let first = w.chain().taps().lock().unwrap()[&(key(wallet()), q.taps[0].id.clone())];
    assert!(first.closed_at().is_some(), "{first:?}");
    assert_eq!(w.taps().await.meters()[&q.meter].state(), MeterState::Ended);
    // The balance it topped up stays in the account view.
    let view = w
        .market()
        .llm_overview(w.inference(), w.lenders(), buyer(), None)
        .await
        .unwrap();
    assert_eq!(view["wallets"][0]["wallet"], wallet(), "{view}");
    assert_eq!(w.chain().balance(wallet()), 1_000_000);
    assert!(w.chain().refused().lock().unwrap().is_empty());

    // A quote the wallet opened none of lapses, and keeps the wallet too.
    let q = w.quote(1_000_000).await.unwrap();
    assert_eq!(
        w.market()
            .tap_stop(buyer(), &q.meter, Some(wallet()))
            .await
            .unwrap(),
        MeterState::Lapsed
    );
    assert_eq!(
        w.taps().await.meters()[&q.meter].wallet().as_deref(),
        Some(wallet())
    );
}

#[tokio::test]
async fn a_wallet_that_copies_the_quoted_taps_first_changes_nothing() {
    let w = world().await;
    let q = w.quote(1_000_000).await.unwrap();
    // Someone who saw the quote's ids opens them first, with no balance.
    w.chain().open(thief(), &q, |_, _| {});
    // Only the wallet that opened them can confirm them.
    assert!(w
        .market()
        .tap_confirm(buyer(), &q.meter, wallet())
        .await
        .is_err());
    assert!(matches!(
        w.market()
            .tap_confirm(buyer(), &q.meter, "not-a-wallet")
            .await,
        Err(MarketError::Invalid(_))
    ));
    w.chain().top_up(wallet(), 5_000_000);
    w.chain().open(wallet(), &q, |_, _| {});
    assert_eq!(
        w.market()
            .tap_confirm(
                buyer(),
                &q.meter,
                &wallet().to_uppercase().replace("0X", "0x")
            )
            .await
            .unwrap(),
        MeterState::Open
    );
    assert_eq!(
        w.taps().await.meters()[&q.meter].wallet().as_deref(),
        Some(wallet())
    );
    w.groups_pass().await;
    w.ask(&q.meter, "a story", 100).await.unwrap();
    w.later(25 * hour()).await;
    w.market().taps_pass().await;
    assert!(w.chain().refused().lock().unwrap().is_empty());
    assert_eq!(w.chain().balance(wallet()), 5_000_000 - 209);
    assert_eq!(w.chain().balance(thief()), 0);
}
