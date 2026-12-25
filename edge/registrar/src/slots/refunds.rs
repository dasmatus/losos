//! Money back for time a seller did not serve.

use super::{advance, held, offline_in_slot, refund_share, running, volume_watch};
use crate::market::{EscrowStep, MarketState, RefundReason};

/// Money back for time a seller did not serve.
pub struct Refunds;

impl Refunds {
    /// Held, running orders whose seller has been offline for `limit` seconds in
    /// a row, or twice that in all since the order was paid: end the slot and
    /// give the buyer back the share not delivered. Returns `(order id, refund)`.
    pub fn refund_offline(state: &mut MarketState, now: u64, limit: u64) -> Vec<(String, u64)> {
        let due: Vec<(String, u64)> = state
            .orders()
            .values()
            .filter(|o| held(o) && running(o, now))
            .filter_map(|o| {
                let streak = state.presence().get(o.seller()).map_or(0, |p| p.streak);
                let offline = offline_in_slot(state, o);
                (streak >= limit || offline >= limit.saturating_mul(2))
                    .then(|| (o.id().clone(), refund_share(o, offline, now)))
            })
            .collect();
        for (id, refund) in &due {
            let Some(o) = state.orders_mut().get_mut(id) else {
                continue;
            };
            if *refund >= o.amount() {
                advance(
                    o,
                    EscrowStep::Refund,
                    Some(RefundReason::SellerOffline),
                    None,
                );
            } else {
                advance(
                    o,
                    EscrowStep::Split,
                    Some(RefundReason::SellerOffline),
                    Some(*refund),
                );
            }
            o.set_expires_at(Some(now));
        }
        due
    }

    /// Held, running storage orders whose bought volume has not answered for
    /// `limit` seconds in a row, or twice that in all since the order was paid:
    /// end the slot and give the buyer back the share not delivered. The volume
    /// is what the buyer paid for, so a volume that stopped answering counts
    /// against the seller exactly as an offline box does ([`refund_offline`]).
    // Returns `(order id, refund)`.
    pub fn refund_volume_down(state: &mut MarketState, now: u64, limit: u64) -> Vec<(String, u64)> {
        let due: Vec<(String, u64)> = state
            .orders()
            .values()
            .filter(|o| held(o) && running(o, now) && volume_watch(state, now).contains(o.id()))
            .filter_map(|o| {
                let p = state.volume_presence().get(o.id())?;
                let down = p.streak >= limit || p.offline >= limit.saturating_mul(2);
                down.then(|| (o.id().clone(), refund_share(o, p.offline, now)))
            })
            .collect();
        for (id, refund) in &due {
            let Some(o) = state.orders_mut().get_mut(id) else {
                continue;
            };
            if *refund >= o.amount() {
                advance(o, EscrowStep::Refund, Some(RefundReason::VolumeDown), None);
            } else {
                advance(
                    o,
                    EscrowStep::Split,
                    Some(RefundReason::VolumeDown),
                    Some(*refund),
                );
            }
            o.set_expires_at(Some(now));
        }
        due
    }
}
