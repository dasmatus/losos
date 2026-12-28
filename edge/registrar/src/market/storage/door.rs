//! The key of a backup door, which only the buyer sets.

use crate::market::{now_secs, Door, Market, MarketError, OpenDoor};

impl Door {
    /// Whether `hash` is the shape of a key: 64 lowercase hex characters.
    #[must_use]
    pub fn is_key(hash: &str) -> bool {
        let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        hash.len() == 64 && hash.bytes().all(hex)
    }
}

impl Market {
    /// See [`crate::market::MarketState::open_door`].
    pub async fn open_door(&self, order_id: &str, hash: &str) -> Option<OpenDoor> {
        let state = self.state.lock().await;
        state.open_door(order_id, hash, now_secs())
    }

    /// Set the key of the door to `buyer`'s storage `order_id`, in place of
    /// the one an erased box had.
    /// # Errors
    /// Not the buyer's own running storage (`NotFound`, whether or not the
    /// order exists), or a key of the wrong shape.
    pub async fn set_door(
        &self,
        order_id: &str,
        buyer: &str,
        hash: &str,
    ) -> Result<(), MarketError> {
        if !Door::is_key(hash) {
            return Err(MarketError::Invalid("the door key is not a SHA-256 in hex"));
        }
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let order = next.orders.get(order_id);
        if !order.is_some_and(|order| order.buyer == buyer && order.is_watched(now_secs())) {
            return Err(MarketError::NotFound);
        }
        let door = next.doors.get_mut(order_id).ok_or(MarketError::NotFound)?;
        if door.key == hash {
            return Ok(());
        }
        door.key = hash.to_string();
        self.commit(&mut state, next).await
    }
}
