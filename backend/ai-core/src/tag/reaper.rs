//! Ageing out finished asks once their page had time to read them. An ask
//! that still runs or waits is never taken.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::time::Duration;

use super::job::Job;
use super::pressure::{Sweep, SweepReason};

/// When each finished ask was first seen finished, on the runner's own
/// clock.
#[derive(Debug, Default)]
pub struct Finished {
    since: BTreeMap<String, Duration>,
}

/// What one sweep did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(started_waiting), copy(reason))]
pub struct Swept {
    reason: SweepReason,
    /// How many asks it saw finished for the first time.
    started_waiting: usize,
}

impl Finished {
    /// Drop from `jobs` those that finished longer ago than the sweep
    /// allows. `now` is the time on the runner's clock.
    pub fn sweep(&mut self, jobs: &mut Vec<Job>, now: Duration, constrained: bool) -> Swept {
        let (threshold, reason) = Sweep::threshold(Sweep::Idle.time(), constrained);
        let mut started_waiting = 0;
        jobs.retain(|job| {
            if !job.is_finished() {
                return true;
            }
            let since = *self.since.entry(job.id().clone()).or_insert_with(|| {
                started_waiting += 1;
                now
            });
            now.saturating_sub(since).as_millis() <= threshold.as_millis()
        });
        self.since
            .retain(|id, _| jobs.iter().any(|job| *job.id() == *id));
        Swept {
            reason,
            started_waiting,
        }
    }
}

#[cfg(test)]
mod tests;
