//! Which quote a payment is held to, and whether enough of it is deep
//! enough. A payment is judged by when the edge first saw it: in the
//! quote's window at the quoted amount, after it at the price now.

use super::{confirmations_for, Quote, Received, Settlement, LATE_TOLERANCE_BPS};

impl Settlement {
    /// The state of an order from the payments its address received.
    /// `fresh` is a quote made now, `None` while the price sources are down.
    pub(crate) fn of(quote: &Quote, received: &[Received], fresh: Option<&Quote>) -> Self {
        if received.is_empty() {
            return Self::Waiting;
        }
        let paid: u128 = received.iter().map(|payment| payment.amount).sum();
        let timely: Vec<&Received> = received
            .iter()
            .filter(|payment| payment.first_seen <= quote.pay_before)
            .collect();
        let in_time: u128 = timely.iter().map(|payment| payment.amount).sum();
        if in_time < quote.amount {
            return if paid == in_time {
                Self::Underpaid {
                    paid,
                    due: quote.amount,
                }
            } else {
                Self::at_fresh(quote, received, paid, fresh)
            };
        }
        let required = confirmations_for(quote.coin, quote.usd_cents);
        let original = Self::covered(paid, quote.amount, timely, required);
        if original.is_paid() || paid == in_time {
            return original;
        }
        // The payments that hold the quote are not deep enough yet and may
        // never be: a late one stands in for them only at the price now.
        let now = Self::at_fresh(quote, received, paid, fresh);
        if now.is_paid() {
            now
        } else {
            original
        }
    }

    /// Some of it came after the quote lapsed: the whole sum measured
    /// against the price now. Within [`LATE_TOLERANCE_BPS`] of it the order
    /// completes, otherwise the buyer tops up or takes a refund.
    fn at_fresh(quote: &Quote, received: &[Received], paid: u128, fresh: Option<&Quote>) -> Self {
        let Some(fresh) = fresh else {
            return Self::Repricing { paid };
        };
        let floor = fresh.amount - fresh.amount * LATE_TOLERANCE_BPS / 10_000;
        if paid < floor {
            return Self::Late {
                paid,
                due_now: fresh.amount,
            };
        }
        let required = confirmations_for(quote.coin, quote.usd_cents);
        let due = paid.min(fresh.amount);
        Self::covered(paid, due, received.iter().collect(), required)
    }

    /// Enough reached the address; how deep is it? The deepest payments are
    /// counted first, so a fresh top-up never holds back an order that older
    /// payments already cover.
    fn covered(paid: u128, due: u128, mut payments: Vec<&Received>, required: u64) -> Self {
        payments.sort_by_key(|payment| std::cmp::Reverse(payment.confirmations));
        let mut covered = 0u128;
        let mut shallowest = u64::MAX;
        for payment in payments {
            covered += payment.amount;
            shallowest = shallowest.min(payment.confirmations);
            if covered >= due {
                break;
            }
        }
        if shallowest == 0 {
            Self::Seen { paid }
        } else if shallowest < required {
            Self::Confirming {
                paid,
                confirmations: shallowest,
                required,
            }
        } else {
            Self::Paid {
                paid,
                extra: paid.saturating_sub(due),
            }
        }
    }
}

#[cfg(test)]
mod tests;
