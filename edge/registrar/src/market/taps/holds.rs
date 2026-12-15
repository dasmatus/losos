//! Money promised to requests still running, per wallet.
//!
//! A request is checked against what its wallet can still pay before the
//! model runs, and billed only when the answer is back. Without a hold, a
//! buyer with several meters on one wallet could start a request on each,
//! every one checked against the whole balance. Each request takes a hold
//! on its reserve while the ledger is locked, and the next check on any
//! meter of the same wallet counts it as spent.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// One running request's reserve.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hold {
    network: String,
    wallet: String,
    amount_e6: u64,
}

/// The holds of every running request, by meter (one request per meter).
#[derive(Debug, Default)]
pub(in crate::market) struct Holds {
    by_meter: Mutex<BTreeMap<String, Hold>>,
}

impl Holds {
    /// What the running requests of `wallet` on `network` may still cost,
    /// millionths of a base unit.
    pub(in crate::market) fn held(&self, network: &str, wallet: &str) -> u64 {
        self.by_meter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .filter(|h| h.network == network && h.wallet == wallet)
            .map(|h| h.amount_e6)
            .fold(0, u64::saturating_add)
    }

    /// Hold `amount_e6` of `wallet` for the request now running on `meter`,
    /// until the returned guard is dropped.
    pub(in crate::market) fn take<'a>(
        &'a self,
        meter: &str,
        network: &str,
        wallet: &str,
        amount_e6: u64,
    ) -> HoldGuard<'a> {
        self.by_meter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                meter.to_string(),
                Hold {
                    network: network.to_string(),
                    wallet: wallet.to_string(),
                    amount_e6,
                },
            );
        HoldGuard {
            holds: self,
            meter: meter.to_string(),
        }
    }
}

/// Lets go of a request's hold when the request ends, however it ends.
pub(in crate::market) struct HoldGuard<'a> {
    holds: &'a Holds,
    meter: String,
}

impl Drop for HoldGuard<'_> {
    fn drop(&mut self) {
        self.holds
            .by_meter
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.meter);
    }
}

#[cfg(test)]
mod tests {
    use super::Holds;

    #[test]
    fn a_hold_counts_for_its_wallet_until_it_is_dropped() {
        let holds = Holds::default();
        let first = holds.take("m1", "base", "0xa", 7);
        let second = holds.take("m2", "base", "0xa", 5);
        let other = holds.take("m3", "base", "0xb", 100);
        assert_eq!(holds.held("base", "0xa"), 12);
        assert_eq!(holds.held("solana", "0xa"), 0);
        drop(first);
        assert_eq!(holds.held("base", "0xa"), 5);
        drop((second, other));
        assert_eq!(holds.held("base", "0xa"), 0);
        assert_eq!(holds.held("base", "0xb"), 0);
    }
}
