use std::path::PathBuf;

use crate::machines::Place;
use crate::market::tests::{opts_at, paid, state_of};
use crate::market::{ledger_path, Door, Kind, Market, MarketError, MarketState, Mode, Order};
use crate::storage::{Berth, Stage, StorageOrder};

/// A storage order whose month ends at `until`, its server at `stage`.
fn sold(id: &str, until: u64, stage: Stage, answered: bool) -> Order {
    let mut order = paid(id, Kind::Storage, 3, "b", Some(until));
    let place = Place::new(0, 25000);
    order.storage = Some(
        StorageOrder::build()
            .berth(Berth::new(place))
            .stage(stage)
            .answered(answered)
            .done(),
    );
    order
}

/// A ledger on disk in a folder of its own, removed when dropped.
struct Ledger(PathBuf);

impl Ledger {
    fn of(name: &str, state: &MarketState) -> Self {
        let dir = std::env::temp_dir().join(format!("market-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let ledger = Self(dir);
        let bytes = serde_json::to_vec(state).expect("JSON");
        std::fs::write(ledger_path(&ledger.file(), Mode::Test), bytes).expect("the ledger");
        ledger
    }

    fn file(&self) -> PathBuf {
        self.0.join("market.json")
    }

    async fn open(&self) -> Market {
        Market::open(opts_at(&self.file())).await.expect("a market")
    }
}

impl Drop for Ledger {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn only_paid_and_running_storage_is_made() {
    let mut waiting = sold("ord_pending", 100, Stage::Placed, false);
    waiting.status = crate::market::OrderStatus::Pending;
    let state = state_of(vec![
        paid("ord_new", Kind::Storage, 5, "b", Some(100)),
        sold("ord_placed", 100, Stage::Placed, false),
        sold("ord_made", 100, Stage::Made, false),
        paid("ord_over", Kind::Storage, 5, "b", Some(50)),
        paid("ord_compute", Kind::Compute, 5, "b", None),
        waiting,
    ]);
    let todo = state.pending_storage(60);
    let todo = todo.iter().map(|order| (&**order.order_id(), order.gib()));
    assert_eq!(
        todo.collect::<Vec<_>>(),
        [("ord_new", 5), ("ord_placed", 3)]
    );
}

#[test]
fn a_lapsed_volume_holds_its_units_until_its_service_is_gone() {
    let mut state = state_of(vec![
        sold("ord_live", 200, Stage::Made, true),
        sold("ord_stopped", 50, Stage::Stopped, true),
        sold("ord_silent", 50, Stage::Made, false),
        paid("ord_never", Kind::Storage, 4, "b", Some(50)),
    ]);
    assert_eq!(crate::market::reserved(&state, "lst_1", 60), 9);
    let over = state.lapsed_storage(60);
    let over = over.iter().map(|order| (&*order.order_id, order.stopped));
    let over: Vec<_> = over.collect();
    assert_eq!(over, [("ord_silent", false), ("ord_stopped", true)]);

    for order in state.orders.values_mut() {
        if let Some(stored) = order.storage.as_mut() {
            stored.set_stage(Stage::Removed);
        }
    }
    assert_eq!(crate::market::reserved(&state, "lst_1", 60), 3);
    assert_eq!(state.lapsed_storage(60), []);
}

#[test]
fn a_door_opens_with_its_own_key_while_the_month_runs() {
    let mut state = state_of(vec![
        sold("ord_a", 100, Stage::Made, true),
        sold("ord_keyless", 100, Stage::Made, true),
        sold("ord_silent", 100, Stage::Made, false),
    ]);
    let key = "0f".repeat(32);
    for (id, key) in [("ord_a", &*key), ("ord_keyless", ""), ("ord_silent", &*key)] {
        let door = Door {
            key: key.to_string(),
            upstream: "ab".repeat(32),
        };
        state.doors.insert(id.to_string(), door);
    }
    let opens = |id: &str, key: &str, now| state.open_door(id, key, now).is_some();
    assert!(opens("ord_a", &key, 50));
    assert!(!opens("ord_a", &"1e".repeat(32), 50));
    assert!(!opens("ord_a", &key, 100), "the month is over");
    assert!(!opens("ord_keyless", "", 50), "no key is no key");
    assert!(!opens("ord_silent", &key, 50), "there is nothing behind it");
    assert!(!opens("ord_b", &key, 50));
}

#[test]
fn a_box_with_sixteen_orders_has_no_room() {
    let mut orders: Vec<Order> = (0..15)
        .map(|at| sold(&format!("ord_{at}"), 100, Stage::Made, true))
        .collect();
    assert!(state_of(orders.clone()).has_berth("s", 50));
    orders.push(paid("ord_last", Kind::Storage, 1, "b", Some(100)));
    let state = state_of(orders);
    assert!(!state.has_berth("s", 50));
    assert!(state.has_berth("another", 50));
}

#[tokio::test]
async fn the_buyer_alone_sets_a_key_and_it_survives_a_restart() {
    let mut state = state_of(vec![
        paid("ord_a", Kind::Storage, 1, "b", Some(u64::MAX)),
        paid("ord_t", Kind::Storage, 1, "b", Some(u64::MAX)),
    ]);
    state.mode = Some(Mode::Test);
    let ledger = Ledger::of("door", &state);
    let market = ledger.open().await;
    let (berth, password) = market
        .place_storage("ord_a")
        .await
        .expect("kept")
        .expect("room");
    let again = market.place_storage("ord_a").await.expect("kept");
    assert_eq!(again, Some((berth, password.clone())), "placed once");
    market
        .mark_storage("ord_a", Stage::Made)
        .await
        .expect("kept");
    let watched = market.watched_storage().await;
    assert_eq!(watched[0].password, password);
    assert!(!watched[0].answered);
    market.mark_storage_answered("ord_a").await.expect("kept");

    let key = "0f".repeat(32);
    for (order, who) in [("ord_a", "other"), ("ord_t", "b"), ("ord_none", "b")] {
        let refused = market.set_door(order, who, &key).await;
        assert!(matches!(refused, Err(MarketError::NotFound)), "{order}");
    }
    let refused = market.set_door("ord_a", "b", "not-hex").await;
    assert!(matches!(refused, Err(MarketError::Invalid(_))));
    market.set_door("ord_a", "b", &key).await.expect("set");

    let market = ledger.open().await;
    let open = market.open_door("ord_a", &key).await.expect("open");
    assert_eq!((open.berth, &open.upstream), (berth, &password));
    // A new key keeps the server's password: the server keeps running.
    let other = "1e".repeat(32);
    market.set_door("ord_a", "b", &other).await.expect("set");
    assert!(market.open_door("ord_a", &key).await.is_none());
    let open = market.open_door("ord_a", &other).await.expect("open");
    assert_eq!(open.upstream, password);

    market
        .mark_storage("ord_a", Stage::Stopped)
        .await
        .expect("kept");
    assert!(market.open_door("ord_a", &other).await.is_none());
    let refused = market.set_door("ord_a", "b", &key).await;
    assert!(matches!(refused, Err(MarketError::NotFound)));
}
