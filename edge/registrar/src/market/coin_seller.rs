//! What a seller is paid in coins.

use super::{CoinSeller, COIN_FEE_GRACE_SECS};

impl CoinSeller {
    /// Add the platform fee of a paid coin order. Credit pays for it first.
    pub fn charge(&mut self, fee: u64, now: u64) {
        let from_credit = fee.min(self.fee_credit);
        self.fee_credit -= from_credit;
        let rest = fee - from_credit;
        if rest == 0 {
            return;
        }
        if self.fees_owed == 0 {
            self.owed_since = Some(now);
        }
        self.fees_owed = self.fees_owed.saturating_add(rest);
    }

    /// Take `paid` off what is owed and return how much of it counted. What
    /// is left over becomes credit when `keep_surplus`, and is not counted
    /// otherwise.
    pub fn settle(&mut self, paid: u64, keep_surplus: bool) -> u64 {
        let credited = paid.min(self.fees_owed);
        self.fees_owed -= credited;
        if self.fees_owed == 0 {
            self.owed_since = None;
        }
        if keep_surplus {
            self.fee_credit = self.fee_credit.saturating_add(paid - credited);
        }
        credited
    }

    /// Whether buyers may not pay this seller in coins now: more than
    /// `limit` is owed, or anything has been owed for
    /// [`COIN_FEE_GRACE_SECS`].
    #[must_use]
    pub fn coins_paused(&self, limit: u64, now: u64) -> bool {
        self.fees_owed > limit
            || (self.fees_owed > 0
                && self
                    .owed_since
                    .is_some_and(|since| now >= since.saturating_add(COIN_FEE_GRACE_SECS)))
    }
}
