//! Rented compute paid from compute orders (`POST /market/compute/rent`).
//! A paid compute order is a credit of vCPU-hours on one seller's share. A
//! rented job draws its worst case from one such order before it is
//! submitted, and runs only on that seller's node.

use serde::{Deserialize, Serialize};

use super::{now_secs, paid_live, Kind, MarketError, MarketState, Order, Sharing};

/// What one job drew: the order that pays for it, whose node it runs on,
/// and the vCPU-hours taken from the order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct ComputeDraw {
    order_id: String,
    seller: String,
    vcpu_hours: u64,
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

    /// Take `need` vCPU-hours from one of `buyer`'s paid compute orders.
    /// Refused when no single live order has that much left on a seller that
    /// still shares compute.
    pub(crate) fn draw(
        &mut self,
        buyer: &str,
        need: u64,
        sharing: &Sharing,
    ) -> Result<ComputeDraw, MarketError> {
        let draw = self
            .compute_source(buyer, need, sharing, now_secs())
            .map(|order| ComputeDraw {
                order_id: order.id.clone(),
                seller: order.seller.clone(),
                vcpu_hours: need,
            })
            .ok_or(MarketError::PaymentRequired(
                "no paid compute order has this many vCPU-hours left",
            ))?;
        let used = self.compute_used.entry(draw.order_id.clone()).or_default();
        *used = used.saturating_add(need);
        Ok(draw)
    }

    /// Give a draw back, for a job the Swarm never took.
    pub(crate) fn return_draw(&mut self, draw: &ComputeDraw) {
        if let Some(used) = self.compute_used.get_mut(&draw.order_id) {
            *used = used.saturating_sub(draw.vcpu_hours);
        }
    }
}

#[cfg(test)]
mod tests;
