//! When a job for a joined LosOS Desktop computer is given up.

use alloc::format;
use alloc::string::String;
use core::time::Duration;

/// The box's patience with one computer.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct DesktopWait<'a> {
    computer: &'a str,
}

impl DesktopWait<'_> {
    /// Why a job queued `waited` seconds ago ends: its computer has a day
    /// to ask for it.
    #[must_use]
    pub fn unasked(self, waited: i64) -> Option<String> {
        (waited > 24 * 3600)
            .then(|| format!("{} did not ask for this job in a day.", self.computer))
    }

    /// Why a running job whose computer last reported `quiet` ago ends: two
    /// minutes is the longest it may go without a word.
    #[must_use]
    pub fn silent(self, quiet: Duration) -> Option<String> {
        (quiet > Duration::from_mins(2))
            .then(|| format!("{} stopped reporting on this job.", self.computer))
    }
}
