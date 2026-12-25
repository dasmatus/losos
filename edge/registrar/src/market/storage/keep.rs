//! Writing down how far each storage order has got.

use crate::market::{Door, Market, MarketError};
use crate::storage::{Berth, Stage, StorageOrder};

impl Market {
    /// The berth of `order_id` and its server's password, both on disk before
    /// the service is made. `None` when no berth is left.
    /// # Errors
    /// The ledger cannot be written, or there is no randomness.
    pub(crate) async fn place_storage(
        &self,
        order_id: &str,
    ) -> Result<Option<(Berth, String)>, MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let order = next.orders.get_mut(order_id).ok_or(MarketError::NotFound)?;
        let kept = order.stored().map(StorageOrder::berth);
        let berth = kept.or_else(|| {
            let taken = state.storage_berths();
            Berth::free(taken, &order.seller, self.opts.storage.ports())
        });
        let Some(berth) = berth else {
            return Ok(None);
        };
        order.storage.get_or_insert(
            StorageOrder::build()
                .berth(berth)
                .stage(Stage::Placed)
                .answered(false)
                .done(),
        );
        let password = match next.doors.get(order_id) {
            Some(door) => door.upstream.clone(),
            None => crate::identity::random_hex(32)
                .ok_or_else(|| MarketError::Store("no randomness for the door".to_string()))?,
        };
        let door = Door {
            key: String::new(),
            upstream: password.clone(),
        };
        next.doors.entry(order_id.to_string()).or_insert(door);
        self.commit(&mut state, next).await?;
        Ok(Some((berth, password)))
    }

    /// Record that `order_id`'s server is as far as `reached`. Once it is off, its
    /// door goes too, and the password with it.
    pub(crate) async fn mark_storage(
        &self,
        order_id: &str,
        reached: Stage,
    ) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let Some(stored) = Self::storage_of(&mut next, order_id) else {
            return Ok(());
        };
        stored.set_stage(reached);
        if !stored.occupies() {
            next.doors.remove(order_id);
        }
        self.commit(&mut state, next).await
    }

    /// Record that `order_id`'s server answered, which is what its seller is
    /// paid for.
    pub(crate) async fn mark_storage_answered(&self, order_id: &str) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let Some(stored) = Self::storage_of(&mut next, order_id) else {
            return Ok(());
        };
        stored.set_answered(true);
        self.commit(&mut state, next).await
    }

    fn storage_of<'a>(
        state: &'a mut crate::market::MarketState,
        order_id: &str,
    ) -> Option<&'a mut StorageOrder> {
        state.orders.get_mut(order_id)?.storage.as_mut()
    }
}
