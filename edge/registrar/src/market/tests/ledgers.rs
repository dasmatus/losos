use super::*;

/// A write that fails leaves the live state as it was, so nothing the
/// caller was told failed is acted on, or committed by a later write.
#[tokio::test]
async fn a_failed_write_changes_nothing_in_memory() {
    let dir = std::env::temp_dir().join(format!("market-commit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut st = state_of(vec![order("p", OrderStatus::Pending, 1, 0)]);
    st.listings.insert("lst_1".into(), listing("lst_1", true));
    st.sellers.insert(
        "s".into(),
        Seller {
            box_uuid: None,
            payout: None,
            payout_solana: None,
        },
    );
    st.mode = Some(Mode::Test);
    let file = dir.join("market.json");
    std::fs::write(
        ledger_path(&file, Mode::Test),
        serde_json::to_vec(&st).unwrap(),
    )
    .unwrap();
    let market = Market::open(opts_at(&file)).await.unwrap();
    // Every write now fails: the directory it renames into is gone.
    std::fs::remove_dir_all(&dir).unwrap();

    assert!(market.close_listing("s", "lst_1").await.is_err());
    assert!(market.place_storage("p").await.is_err());
    assert_eq!(market.state.lock().await.state, st);
}

#[test]
fn each_mode_has_its_own_ledger_file() {
    let file = Path::new("/var/lib/losos-registrar/market.json");
    assert_eq!(ledger_path(file, Mode::Live), file);
    assert_eq!(
        ledger_path(file, Mode::Test),
        Path::new("/var/lib/losos-registrar/market-test.json")
    );
    assert_eq!(
        ledger_path(Path::new("/m/market"), Mode::Test),
        Path::new("/m/market-test")
    );
}

/// A ledger stamped with the other mode is a mix-up, not an empty market.
#[tokio::test]
async fn a_ledger_of_the_other_mode_is_refused() {
    let dir = std::env::temp_dir().join(format!("market-stamp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("market.json");
    let live = MarketState {
        mode: Some(Mode::Live),
        ..MarketState::default()
    };
    std::fs::write(
        ledger_path(&file, Mode::Test),
        serde_json::to_vec(&live).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        Market::open(opts_at(&file)).await,
        Err(MarketError::Store(_))
    ));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_closed_listing_is_kept_only_while_an_order_names_it() {
    let mut st = state_of(vec![order("o", OrderStatus::Paid, 1, 0)]);
    for l in [
        listing("lst_1", false),
        listing("lst_open", true),
        listing("lst_gone", false),
    ] {
        st.listings.insert(l.id.clone(), l);
    }
    assert_eq!(expire_stale(&mut st, 10), (vec![], 1));
    let left: Vec<&str> = st.listings.keys().map(String::as_str).collect();
    assert_eq!(left, ["lst_1", "lst_open"]);
}

#[test]
fn the_account_history_is_bounded_and_keeps_live_orders() {
    let now = 10 * ENTITLEMENT_SECS;
    let mut orders: Vec<Order> = (0..ACCOUNT_HISTORY as u64 + 50)
        .map(|i| order(&format!("old{i:03}"), OrderStatus::Expired, 1, i))
        .collect();
    orders.push(paid("live", Kind::Storage, 1, "b", Some(now + 1)));
    let st = state_of(orders);
    let view = history(st.orders.values(), &st, now, None);
    assert_eq!(view.len(), ACCOUNT_HISTORY);
    assert_eq!(view[0].id, "live");
    // Then newest first.
    assert_eq!(view[1].id, format!("old{:03}", ACCOUNT_HISTORY + 49));
}
