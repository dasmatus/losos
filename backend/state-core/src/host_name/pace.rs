//! How often a box may draw its name again.

/// How often the box may draw its name again on its own. Anything on the LAN
/// can answer for `<name>.local`; without a pace, one that answers for every
/// name would keep a two-core box rebuilding.
#[derive(Debug, Clone, Copy)]
pub(super) enum Pace {
    Daily,
}

impl Pace {
    fn seconds(self) -> u64 {
        match self {
            Pace::Daily => 86_400,
        }
    }

    /// Whether a redraw at `last` still holds the next one back at `now`.
    pub(super) fn holds(self, last: Option<u64>, now: u64) -> bool {
        last.is_some_and(|at| now.saturating_sub(at) < self.seconds())
    }
}
