//! Recording a coin order's address on the ledger, once it is derived,
//! unless the order or the address went to someone else meanwhile.

use super::{CoinPayment, CoinView, Market, MarketError, OrderStatus};
use crate::coins::Settlement;

impl Market {
    /// Give `order_id` the address in `payment` and move the seller's key
    /// (`descriptor`) past its index.
    pub(super) async fn record_coin_payment(
        &self,
        buyer: &str,
        order_id: &str,
        payment: CoinPayment,
        descriptor: &str,
    ) -> Result<CoinView, MarketError> {
        let coin = payment.quote.coin();
        let index = payment.index;
        let address = payment.address.clone();
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let o = next
            .orders
            .get_mut(order_id)
            .filter(|o| o.buyer == buyer && o.status == OrderStatus::Pending)
            .ok_or(MarketError::Conflict(
                "this order is no longer held; order again",
            ))?;
        if o.coin
            .as_ref()
            .is_some_and(|c| !matches!(c.settlement, None | Some(Settlement::Waiting)))
        {
            return Err(MarketError::Conflict(
                "a payment already reached this order's address",
            ));
        }
        // Two orders paid at once can be handed the same next address; the
        // second to get here asks again for the one after.
        if state.orders.values().any(|other| {
            other.id != order_id && other.coin.as_ref().is_some_and(|c| c.address == address)
        }) {
            return Err(MarketError::Conflict(
                "another order was given that address just now; try again",
            ));
        }
        let o = next.orders.get_mut(order_id).ok_or(MarketError::NotFound)?;
        o.coin = Some(payment);
        let view = CoinView::of(order_id, o.coin.as_ref().expect("just set"));
        let seller = o.seller.clone();
        if let Some(k) = next
            .coin_sellers
            .get_mut(&seller)
            .and_then(|s| s.keys.get_mut(coin.key()))
            .filter(|k| k.descriptor == descriptor)
        {
            k.next = k.next.max(index.saturating_add(1));
        }
        self.commit(&mut state, next).await?;
        Ok(view)
    }
}
