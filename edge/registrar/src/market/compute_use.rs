//! Rented compute paid from compute orders (`POST /market/compute/rent`).
//! A paid compute order is a credit of vCPU-hours on one seller's share. A
//! rented job draws its worst case from one such order before it is
//! submitted, and runs only on that seller's node.

use super::{now_secs, paid_live, Kind, Market, MarketError, MarketState, Order, Sharing};

/// What one job drew: the order that pays for it, whose node it runs on,
/// and the vCPU-hours taken from the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputeDraw {
    pub order_id: String,
    pub seller: String,
    pub vcpu_hours: u64,
}

impl MarketState {
    /// vCPU-hours of a compute order that no job has drawn yet.
    fn compute_left(&self, order: &Order) -> u64 {
        let used = self.compute_used.get(&order.id).copied().unwrap_or(0);
        order.quantity.saturating_sub(used)
    }

    /// The live paid compute order of `buyer` that alone covers `need`,
    /// from a seller still sharing compute, soonest to lapse first.
    pub(crate) fn compute_source(
        &self,
        buyer: &str,
        need: u64,
        sharing: &Sharing,
        now: u64,
    ) -> Option<&Order> {
        self.orders
            .values()
            .filter(|order| {
                order.kind == Kind::Compute
                    && order.buyer == buyer
                    && paid_live(order, now)
                    && sharing.allows(&order.seller, Kind::Compute)
                    && self.compute_left(order) >= need
            })
            .min_by_key(|order| (order.expires_at.unwrap_or(u64::MAX), order.id.as_str()))
    }
}

impl Market {
    /// Take `need` vCPU-hours from one of `buyer`'s paid compute orders.
    ///
    /// # Errors
    /// [`MarketError::PaymentRequired`] when no single live order has that
    /// much left on a seller that still shares compute.
    pub async fn draw_compute(
        &self,
        buyer: &str,
        need: u64,
        sharing: &Sharing,
    ) -> Result<ComputeDraw, MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let draw = next
            .compute_source(buyer, need, sharing, now_secs())
            .map(|order| ComputeDraw {
                order_id: order.id.clone(),
                seller: order.seller.clone(),
                vcpu_hours: need,
            })
            .ok_or(MarketError::PaymentRequired(
                "no paid compute order has this many vCPU-hours left",
            ))?;
        let used = next.compute_used.entry(draw.order_id.clone()).or_default();
        *used = used.saturating_add(need);
        self.commit(&mut state, next).await?;
        Ok(draw)
    }

    /// Give a draw back, for a job the cluster never took.
    ///
    /// # Errors
    /// [`MarketError::Store`] when the ledger cannot be written.
    pub async fn return_compute(&self, draw: &ComputeDraw) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        if let Some(used) = next.compute_used.get_mut(&draw.order_id) {
            *used = used.saturating_sub(draw.vcpu_hours);
        }
        self.commit(&mut state, next).await
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{MarketState, Sharing};
    use crate::window::ComputeWindow;

    fn compute_order(id: &str, seller: &str, hours: u64, expires_at: u64) -> super::Order {
        serde_json::from_value(serde_json::json!({
            "id": id, "listing_id": "lst", "buyer": "buyer", "seller": seller,
            "kind": "compute", "quantity": hours, "unit_price": 1, "amount": hours,
            "fee": 0, "currency": "usd", "status": "paid", "created_at": 1,
            "paid_at": 1, "expires_at": expires_at
        }))
        .expect("an order")
    }

    fn sharing(sellers: &[&str]) -> Sharing {
        let windows: BTreeMap<String, ComputeWindow> = sellers
            .iter()
            .map(|seller| {
                let window = serde_json::from_value(serde_json::json!({
                    "share_compute": true, "window_start": "00:00", "window_end": "00:00"
                }))
                .expect("a window");
                ((*seller).to_string(), window)
            })
            .collect();
        Sharing::from_windows(&windows)
    }

    fn state(orders: Vec<super::Order>) -> MarketState {
        let mut state = MarketState::default();
        for order in orders {
            state.orders.insert(order.id.clone(), order);
        }
        state
    }

    #[test]
    fn no_paid_order_means_no_job() {
        let ledger = state(vec![]);
        assert!(ledger
            .compute_source("buyer", 1, &sharing(&["seller"]), 10)
            .is_none());
    }

    #[test]
    fn a_job_draws_from_the_order_that_lapses_first() {
        let ledger = state(vec![
            compute_order("ord_late", "seller", 8, 1_000),
            compute_order("ord_soon", "seller", 8, 500),
        ]);
        let source = ledger.compute_source("buyer", 4, &sharing(&["seller"]), 10);
        assert_eq!(source.map(|order| order.id.as_str()), Some("ord_soon"));
    }

    #[test]
    fn drawn_hours_are_not_drawn_twice() {
        let mut ledger = state(vec![compute_order("ord_a", "seller", 4, 1_000)]);
        ledger.compute_used.insert("ord_a".into(), 3);
        assert!(ledger
            .compute_source("buyer", 2, &sharing(&["seller"]), 10)
            .is_none());
        assert!(ledger
            .compute_source("buyer", 1, &sharing(&["seller"]), 10)
            .is_some());
    }

    #[test]
    fn lapsed_orders_others_orders_and_idle_sellers_pay_nothing() {
        let ledger = state(vec![compute_order("ord_a", "seller", 4, 100)]);
        let shares = sharing(&["seller"]);
        assert!(ledger.compute_source("buyer", 1, &shares, 200).is_none());
        assert!(ledger.compute_source("someone", 1, &shares, 10).is_none());
        assert!(ledger
            .compute_source("buyer", 1, &sharing(&[]), 10)
            .is_none());
    }
}
