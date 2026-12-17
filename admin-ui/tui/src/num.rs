//! Number conversions that keep what `as` did, saturating at the ends and
//! NaN to zero, without the cast clippy warns about.

use num_traits::ToPrimitive;

/// A float rounded or floored already, as a whole count.
pub(crate) trait Whole {
    /// Saturating: below zero and NaN are 0, too large is `usize::MAX`.
    fn saturating_usize(self) -> usize;
}

impl Whole for f64 {
    fn saturating_usize(self) -> usize {
        self.to_usize()
            .unwrap_or(if self > 0.0 { usize::MAX } else { 0 })
    }
}

/// A count as a float, for a share of it.
pub(crate) trait Float {
    /// The nearest float; exact below 2^53.
    fn float(self) -> f64;
}

impl Float for usize {
    fn float(self) -> f64 {
        self.to_f64().unwrap_or(f64::MAX)
    }
}

/// A count of terminal cells, as ratatui wants it.
pub(crate) trait Cells {
    /// Saturating at `u16::MAX`, past any terminal.
    fn cells(self) -> u16;
}

impl Cells for usize {
    fn cells(self) -> u16 {
        u16::try_from(self).unwrap_or(u16::MAX)
    }
}
