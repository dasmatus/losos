//! Traefik's counters, and what changed between two readings.

use super::{grown, Counters};
use alloc::format;
use alloc::vec::Vec;

impl Counters {
    /// A whole, non-negative `value` as `u64`, as `as` would: NaN is 0, and
    /// anything past `u64::MAX` (infinity too) is `u64::MAX`.
    pub(super) fn integer(value: f64) -> u64 {
        if value.is_nan() || value <= 0.0 {
            return 0;
        }
        format!("{:.0}", value.trunc()).parse().unwrap_or(u64::MAX)
    }

    #[must_use]
    pub fn requests(&self) -> f64 {
        self.codes.iter().sum()
    }

    /// What was added since `before`.
    #[must_use]
    pub fn since(&self, before: &Counters) -> Counters {
        let mut codes = [0.0; 5];
        for (i, c) in codes.iter_mut().enumerate() {
            *c = grown(self.codes[i], before.codes[i]);
        }
        Counters {
            codes,
            bytes_in: grown(self.bytes_in, before.bytes_in),
            bytes_out: grown(self.bytes_out, before.bytes_out),
            buckets: self
                .buckets
                .iter()
                .map(|(le, n)| {
                    (
                        le.clone(),
                        grown(*n, before.buckets.get(le).copied().unwrap_or(0.0)),
                    )
                })
                .collect(),
        }
    }

    /// The 95th percentile answer time in milliseconds, read off the
    /// buckets the way Prometheus' `histogram_quantile` does: linearly
    /// inside the bucket the rank falls in. None with no requests.
    #[must_use]
    pub fn p95_ms(&self) -> Option<f64> {
        let mut bounds: Vec<(f64, f64)> = self
            .buckets
            .iter()
            .filter_map(|(le, n)| {
                let le = if le == "+Inf" {
                    f64::INFINITY
                } else {
                    le.parse().ok()?
                };
                Some((le, *n))
            })
            .collect();
        bounds.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total = bounds.last()?.1;
        if total <= 0.0 {
            return None;
        }
        let rank = 0.95 * total;
        let (mut lower, mut below) = (0.0_f64, 0.0_f64);
        for (le, count) in bounds {
            if count >= rank {
                if le.is_infinite() {
                    // Slower than every bound: the last bound is all that is known.
                    return Some((lower * 1000.0).round());
                }
                let inside = count - below;
                let share = if inside > 0.0 {
                    (rank - below) / inside
                } else {
                    1.0
                };
                return Some(((lower + (le - lower) * share) * 1000.0).round());
            }
            lower = le;
            below = count;
        }
        None
    }
}
