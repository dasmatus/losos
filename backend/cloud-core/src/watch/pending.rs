//! The changes waiting for their scan. Moments are durations since
//! whatever start the caller counts from.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::time::Duration;

/// How long changes wait.
#[derive(Debug, Clone, Copy)]
pub enum Pause {
    /// Scan once nothing has changed for this long.
    Quiet = 700,
    /// And at the latest this long after the first change, so a long copy
    /// shows up in pieces rather than only at its end.
    AtMost = 5000,
}

impl Pause {
    #[must_use]
    pub fn length(self) -> Duration {
        Duration::from_millis(self as u64)
    }
}

/// The changes waiting for their scan: a name, relative to its owner's
/// `files/`, and when the first of them came.
#[derive(Debug, Default)]
pub struct Pending {
    names: BTreeSet<(String, String)>,
    since: Option<Duration>,
    last: Option<Duration>,
}

impl Pending {
    pub fn add(&mut self, owner: &str, path: String, now: Duration) {
        self.names.insert((owner.to_owned(), path));
        self.since.get_or_insert(now);
        self.last = Some(now);
    }

    /// How long to wait for more events before scanning, or `None` with
    /// nothing pending.
    #[must_use]
    pub fn wait(&self, now: Duration) -> Option<Duration> {
        let (since, last) = (self.since?, self.last?);
        let quiet = (last + Pause::Quiet.length()).saturating_sub(now);
        let cap = (since + Pause::AtMost.length()).saturating_sub(now);
        Some(quiet.min(cap))
    }

    /// The names to scan, without those a pending folder above them covers.
    pub fn take(&mut self) -> Vec<(String, String)> {
        self.since = None;
        self.last = None;
        let mut out: Vec<(String, String)> = Vec::new();
        for (owner, path) in core::mem::take(&mut self.names) {
            // BTreeSet order puts `a` before `a/b`, so a covering folder is
            // always already in `out`.
            let covered = out.iter().any(|(other, folder)| {
                *other == owner && (folder.is_empty() || path.starts_with(&format!("{folder}/")))
            });
            if !covered {
                out.push((owner, path));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
