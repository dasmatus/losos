//! Recording what a settling pass found: a paid coin order is marked paid
//! and its platform fee charged to the seller.

use super::coin_settle::Found;
use super::{pending_live, Market, OrderStatus, ENTITLEMENT_SECS};
use crate::action::Action;

impl Market {
    /// Write `found` to the ledger, if anything in it is news.
    pub(super) async fn record_settlements(&self, found: Vec<Found>, now: u64) {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let mut changed = false;
        for Found {
            id,
            settlement,
            txs,
            network,
            first_seen,
        } in found
        {
            let Some(o) = next.orders.get_mut(&id) else {
                continue;
            };
            if o.status == OrderStatus::Paid {
                continue;
            }
            let live = pending_live(o, now);
            let Some(c) = o.coin.as_mut() else {
                continue;
            };
            if c.settlement.as_ref() == Some(&settlement)
                && c.txs == txs
                && c.first_seen == first_seen
            {
                continue;
            }
            changed = true;
            let paid = settlement.is_paid();
            c.settlement = Some(settlement);
            c.txs = txs;
            c.first_seen = first_seen;
            if !paid {
                continue;
            }
            let coin = c.quote.coin;
            if !live {
                tracing::warn!(
                    target: Action::Market.target(),
                    "order {id} was paid in {} after its hold lapsed; its units are still free, so it is fulfilled",
                    coin.ticker(),
                );
            }
            o.status = OrderStatus::Paid;
            o.tx_hash = c.txs.first().cloned();
            o.paid_network = network.or_else(|| Some(coin.key().to_string()));
            o.paid_at = Some(now);
            o.expires_at = Some(now + ENTITLEMENT_SECS);
            let (seller, fee) = (o.seller.clone(), o.fee);
            next.coin_sellers
                .entry(seller)
                .or_default()
                .charge(fee, now);
            tracing::info!(
                target: Action::Market.target(),
                "order {id} is paid in {}",
                coin.ticker(),
            );
        }
        if changed {
            if let Err(e) = self.commit(&mut state, next).await {
                tracing::error!(
                    target: Action::Market.target(),
                    "could not record coin payments: {e}",
                );
            }
        }
    }
}
