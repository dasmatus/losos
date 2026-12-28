//! Slots: a paid order is a month of what the seller's box lends, and the
//! money for it waits until the month is over.
//!
//! While a slot runs:
//!
//!   * the seller cannot stop selling the listing it was bought from
//!     ([`locked_until`]), so an offer someone has paid for stays an offer;
//!   * the payment is held, in `LososEscrow` for USDC on an EVM network or in
//!     the `losos-escrow` program on Solana, and the seller is paid out only
//!     once the slot is over ([`releasable`]);
//!   * the edge watches the seller's box ([`observe`]). When it has been
//!     offline for the operator's limit in a row (a day by default), or for
//!     twice that in all during the slot, the buyer gets back the share of the
//!     slot that was not delivered and the seller keeps the rest
//!     ([`refund_offline`]).
//!
//! Neither side can run with the money. The seller is paid for what was
//! delivered and nothing before it was; the buyer cannot trigger a refund at
//! all, and cannot take a held deposit back before the edge has paid the
//! seller ([`release_due`] pays out well inside the escrow's deadline).
//!
//! Bitcoin, Monero, Zcash and Solana USDC go straight to the seller's own
//! wallet, which the edge holds no key to, so those orders lock the listing
//! but have nothing that can be held or refunded.
//!
//! Only offline time the edge saw counts. A pass that comes long after the
//! last one (the edge was down, or too busy to hear heartbeats) adds nothing,
//! so an edge outage never turns into refunds.
//!
//! Everything here is a pure function over [`MarketState`];
//! `crate::market::Market` persists it and `crate::server` says who is online.

mod refunds;

use super::market::Escrow;
pub use refunds::Refunds;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::market::{
    delivered, usdc_deadline, EscrowStep, MarketState, Order, OrderStatus, RefundReason,
};

/// How long a seller's box may be offline in a row before its buyers are
/// refunded, unless the operator says otherwise
/// (`--market-offline-refund-after`). Twice this in all during one slot does
/// the same, so a box that comes back for a minute a day is not a way around
/// it.
pub const DEFAULT_OFFLINE_SECS: u64 = 24 * 60 * 60;

/// How long after a slot ends the edge pays the seller out by itself, when
/// the seller has not asked sooner.
pub const AUTO_PAYOUT_SECS: u64 = 24 * 60 * 60;

/// How long before an escrow deadline the edge pays out at the latest. Past
/// the deadline the buyer could take the deposit back alone, for a slot that
/// was delivered.
pub const DEADLINE_MARGIN_SECS: u64 = 2 * 24 * 60 * 60;

/// How long after payment a slot may still be waiting to be set up (a claim
/// that never bound, machines never created) before the buyer is refunded.
pub const UNDELIVERED_SECS: u64 = 23 * 60 * 60;

/// What the edge knows about one seller's box while it has a running slot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(streak, offline), build)]
pub struct Presence {
    /// The last pass that found the box online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seen_at: Option<u64>,
    /// Seconds offline in a row, as far as the edge watched.
    #[serde(default)]
    streak: u64,
    /// Seconds offline in all, the same way. Each order keeps the value at
    /// its payment ([`Order::offline_base`]) and counts only what came after.
    #[serde(default)]
    offline: u64,
}

/// Whether an order's money is held: paid, and its escrow deposit still
/// waiting for the slot to end.
#[must_use]
pub fn held(o: &Order) -> bool {
    o.status() == OrderStatus::Paid && step_of(o) == Some(EscrowStep::Held)
}

/// The step of whatever holds the order's money, if anything does.
#[must_use]
pub fn step_of(o: &Order) -> Option<EscrowStep> {
    o.escrow().as_ref().map(Escrow::step)
}

/// Move the order's held money on to `step`.
fn advance(o: &mut Order, step: EscrowStep, reason: Option<RefundReason>, refund: Option<u64>) {
    if let Some(e) = o.escrow_mut().as_mut() {
        e.set_step(step);
        e.set_reason(reason);
        e.set_refund(refund);
    }
}

/// Whether the slot is still running at `now`.
#[must_use]
pub fn running(o: &Order, now: u64) -> bool {
    o.status() == OrderStatus::Paid && o.expires_at().is_some_and(|end| now < end)
}

/// Until when the seller may not stop selling `listing_id`: the end of the
/// last slot running on it. `None` when nothing paid for is running.
#[must_use]
pub fn locked_until(state: &MarketState, listing_id: &str, now: u64) -> Option<u64> {
    state
        .orders()
        .values()
        .filter(|o| *o.listing_id() == listing_id && running(o, now))
        .filter_map(Order::expires_at)
        .max()
}

/// The sellers whose boxes the edge watches: those with held money for a
/// slot that is still running.
#[must_use]
pub fn watched(state: &MarketState, now: u64) -> BTreeSet<String> {
    state
        .orders()
        .values()
        .filter(|o| held(o) && running(o, now))
        .map(|o| o.seller().clone())
        .collect()
}

/// What changed in one [`observe`] pass.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Observed {
    /// A box went offline, or came back. Worth writing down at once: a lost
    /// reset would count an online box as offline.
    turned: bool,
}

/// Count the time since the last pass against every watched seller whose
/// box is not in `online`. `can_tell` is false when the edge could not have
/// heard the boxes (it shed heartbeats); such a pass, and one that comes more
/// than `max_gap` seconds after the last, counts nothing.
pub fn observe(
    state: &mut MarketState,
    online: &BTreeSet<String>,
    now: u64,
    can_tell: bool,
    max_gap: u64,
) -> Observed {
    let interval = match state.presence_tick() {
        Some(tick) if can_tell && now >= tick && now - tick <= max_gap => now - tick,
        _ => 0,
    };
    state.set_presence_tick(Some(now));
    let watch = watched(state, now);
    state
        .presence_mut()
        .retain(|seller, _| watch.contains(seller));
    let mut out = Observed::default();
    for seller in watch {
        let p = state.presence_mut().entry(seller.clone()).or_default();
        if online.contains(&seller) {
            out.turned |= p.streak > 0;
            p.streak = 0;
            p.seen_at = Some(now);
        } else if interval > 0 {
            out.turned |= p.streak == 0;
            p.streak = p.streak.saturating_add(interval);
            p.offline = p.offline.saturating_add(interval);
        }
    }
    out
}

/// The seller's offline seconds counted since `o` was paid.
#[must_use]
pub fn offline_in_slot(state: &MarketState, o: &Order) -> u64 {
    state
        .presence()
        .get(o.seller())
        .map_or(0, |p| p.offline.saturating_sub(o.offline_base()))
}

/// What `o` gives back when the box stops delivering at `now`: the share of
/// the slot still to come plus the share it was already offline, rounded up
/// to the minor unit. All of it when nothing was ever [`delivered`].
#[must_use]
pub fn refund_share(o: &Order, offline: u64, now: u64) -> u64 {
    let (Some(start), Some(end), true) = (o.paid_at(), o.expires_at(), delivered(o)) else {
        return o.amount();
    };
    let slot = end.saturating_sub(start);
    if slot == 0 {
        return o.amount();
    }
    let unserved = end.saturating_sub(now).saturating_add(offline).min(slot);
    let share = (u128::from(o.amount()) * u128::from(unserved)).div_ceil(u128::from(slot));
    u64::try_from(share).unwrap_or(o.amount()).min(o.amount())
}

/// The storage orders whose volume the edge watches: paid, live, and the
/// server has answered before.
fn volume_watch(state: &MarketState, now: u64) -> BTreeSet<String> {
    let orders = state
        .orders()
        .values()
        .filter(|order| order.is_watched(now));
    orders.map(|order| order.id().clone()).collect()
}

/// Count the time since the last pass against every bought volume that did
/// not answer (`answers` has `false`, or nothing, for it). `can_tell` is
/// false when the edge could not have probed at all (its tunnel is down); such a
/// pass, and one that comes more than `max_gap` seconds after the last,
/// counts nothing — an edge outage never turns into refunds.
///
/// This is [`observe`] for the buyer's side of a storage order: the key is
/// the order id, not the seller.
pub fn observe_volumes(
    state: &mut MarketState,
    answered: &BTreeMap<String, bool>,
    now: u64,
    can_tell: bool,
    max_gap: u64,
) -> Observed {
    let interval = match state.volume_tick() {
        Some(tick) if can_tell && now >= tick && now - tick <= max_gap => now - tick,
        _ => 0,
    };
    state.set_volume_tick(Some(now));
    let watch = volume_watch(state, now);
    state
        .volume_presence_mut()
        .retain(|id, _| watch.contains(id));
    let mut out = Observed::default();
    for id in watch {
        let p = state.volume_presence_mut().entry(id.clone()).or_default();
        if answered.get(&id).copied().unwrap_or(false) {
            out.turned |= p.streak > 0;
            p.streak = 0;
            p.seen_at = Some(now);
        } else if interval > 0 {
            out.turned |= p.streak == 0;
            p.streak = p.streak.saturating_add(interval);
            p.offline = p.offline.saturating_add(interval);
        }
    }
    out
}

/// Held orders whose slot never got set up within [`UNDELIVERED_SECS`] of
/// payment: give the whole payment back and end the order.
pub fn refund_undelivered(state: &mut MarketState, now: u64) -> Vec<String> {
    let mut refunded = Vec::new();
    for o in state.orders_mut().values_mut() {
        let late = o
            .paid_at()
            .is_some_and(|paid| now >= paid.saturating_add(UNDELIVERED_SECS));
        if !held(o) || delivered(o) || !late {
            continue;
        }
        advance(
            o,
            EscrowStep::Refund,
            Some(RefundReason::NotDelivered),
            None,
        );
        o.set_expires_at(Some(o.expires_at().map_or(now, |at| at.min(now))));
        refunded.push(o.id().clone());
    }
    refunded
}

/// Whether the seller may be paid for `o` now: its money is held, the slot
/// is over and what it bought was set up.
#[must_use]
pub fn releasable(o: &Order, now: u64) -> bool {
    held(o) && o.expires_at().is_some_and(|end| now >= end) && delivered(o)
}

/// Held orders the edge pays out by itself: a day after the slot ended, or,
/// for an escrow deposit, [`DEADLINE_MARGIN_SECS`] before the buyer could
/// take it back alone, whichever comes first.
pub fn release_due(state: &mut MarketState, now: u64) -> Vec<String> {
    let mut released = Vec::new();
    for o in state.orders_mut().values_mut() {
        let after_slot = releasable(o, now)
            && o.expires_at()
                .is_some_and(|end| now >= end.saturating_add(AUTO_PAYOUT_SECS));
        let before_deadline = held(o)
            && delivered(o)
            && o.escrow().is_some()
            && now.saturating_add(DEADLINE_MARGIN_SECS) >= usdc_deadline(o);
        if after_slot || before_deadline {
            advance(o, EscrowStep::Release, None, None);
            released.push(o.id().clone());
        }
    }
    released
}

/// The seller asked to be paid: every sale of theirs that is
/// [`releasable`]. Returns the ids and what they pay the seller.
pub fn release_for(state: &mut MarketState, seller: &str, now: u64) -> (Vec<String>, u64) {
    let mut ids = Vec::new();
    let mut amount = 0u64;
    for o in state
        .orders_mut()
        .values_mut()
        .filter(|o| *o.seller() == seller && releasable(o, now))
    {
        advance(o, EscrowStep::Release, None, None);
        amount = amount.saturating_add(seller_net(o));
        ids.push(o.id().clone());
    }
    (ids, amount)
}

/// While `o`'s money is held for a slot that will be paid out: when the edge
/// pays the seller by itself.
#[must_use]
pub fn payout_at(o: &Order) -> Option<u64> {
    if !held(o) {
        return None;
    }
    let after_slot = o.expires_at()?.saturating_add(AUTO_PAYOUT_SECS);
    if o.escrow().is_some() {
        Some(after_slot.min(usdc_deadline(o).saturating_sub(DEADLINE_MARGIN_SECS)))
    } else {
        Some(after_slot)
    }
}

/// What a sale pays its seller in full.
#[must_use]
pub fn seller_net(o: &Order) -> u64 {
    o.amount()
        .saturating_sub(o.fee())
        .saturating_sub(o.fee_offset())
}

/// What the seller of a split order receives: the share kept, less the fee
/// scaled the same way, rounded down as `LososEscrow.settle` and the gate's
/// transfer do it.
#[must_use]
pub fn split_net(o: &Order, refund: u64) -> u64 {
    let kept = o.amount().saturating_sub(refund);
    if o.amount() == 0 {
        return 0;
    }
    let fee = o.fee().saturating_add(o.fee_offset());
    let fee_kept = u128::from(fee) * u128::from(kept) / u128::from(o.amount());
    kept.saturating_sub(u64::try_from(fee_kept).unwrap_or(kept))
}

/// A seller's held money, as the Market pane shows it next to Pay out.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct PayoutView {
    /// Held for slots still running, minor units.
    held: u64,
    /// Slots that are over and can be paid out now.
    ready: u64,
    /// On its way to the seller.
    paying: u64,
    /// When the next running slot ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    next_at: Option<u64>,
    /// Whether the edge pays out by itself a day after a slot ends.
    auto_after_secs: u64,
}

#[must_use]
pub fn payout_view(state: &MarketState, seller: &str, now: u64) -> PayoutView {
    let mut view = PayoutView {
        auto_after_secs: AUTO_PAYOUT_SECS,
        ..PayoutView::default()
    };
    for o in state.orders().values().filter(|o| *o.seller() == seller) {
        if releasable(o, now) {
            view.ready = view.ready.saturating_add(seller_net(o));
        } else if held(o) {
            view.held = view.held.saturating_add(seller_net(o));
            if let Some(end) = o.expires_at() {
                view.next_at = Some(view.next_at.map_or(end, |n| n.min(end)));
            }
        } else if o.status() == OrderStatus::Paid && step_of(o) == Some(EscrowStep::Release) {
            view.paying = view.paying.saturating_add(seller_net(o));
        }
    }
    view
}

#[cfg(test)]
mod tests;
