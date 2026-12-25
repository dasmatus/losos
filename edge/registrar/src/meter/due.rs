//! What each tap owes now, and what is to be settled.

use super::{Due, MeterState, Taps, WalletView, E6, MAX_ACCRUAL_SECS};
use std::collections::BTreeMap;

/// What each tap owes now, and what is to be settled.
pub struct MeterDue;

impl MeterDue {
    /// Taps worth settling now. `every` is the network's cadence, `at` the
    /// amount that settles at once (zero for any amount); a closed tap, a meter
    /// that is ending and a wallet that asked to withdraw settle at once.
    /// Nothing is ever billed past what the wallet holds.
    #[must_use]
    pub fn due(
        state: &Taps,
        now: u64,
        network: &str,
        every: u64,
        at: u64,
        views: &BTreeMap<String, WalletView>,
    ) -> Vec<Due> {
        let mut out = Vec::new();
        let mut spent: BTreeMap<&str, u64> = BTreeMap::new();
        for tap in state.taps.values() {
            if tap.network != network || !tap.opened || tap.done || tap.settle.is_some() {
                continue;
            }
            let Some(meter) = state.meters.get(&tap.meter) else {
                continue;
            };
            let Some(wallet) = meter.wallet.as_deref() else {
                continue;
            };
            let amount = tap.accrued_e6 / E6;
            if amount == 0 {
                continue;
            }
            let view = views.get(wallet).copied().unwrap_or_default();
            let urgent =
                tap.closed_at.is_some() || meter.state != MeterState::Open || view.asked > 0;
            let old = now.saturating_sub(tap.settled_at) >= every;
            if !(urgent || old || (at > 0 && amount >= at)) {
                continue;
            }
            // The escrow's cap, with the edge's own margin.
            let end = tap.closed_at.unwrap_or(now).min(now);
            let elapsed = end.saturating_sub(tap.settled_at).min(MAX_ACCRUAL_SECS);
            let cap = u64::try_from(u128::from(tap.rate) * u128::from(elapsed) / 3600)
                .unwrap_or(u64::MAX);
            let used = spent.entry(wallet).or_default();
            let left = view.balance.saturating_sub(*used);
            let amount = amount.min(cap).min(left);
            if amount == 0 {
                continue;
            }
            *used += amount;
            out.push(Due {
                tap: tap.id.clone(),
                amount,
            });
        }
        out
    }
}
