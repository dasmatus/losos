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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swept {
    pub reason: SweepReason,
    /// How many asks it saw finished for the first time.
    pub started_waiting: usize,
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
            let since = *self.since.entry(job.id.clone()).or_insert_with(|| {
                started_waiting += 1;
                now
            });
            now.saturating_sub(since).as_millis() <= threshold.as_millis()
        });
        self.since
            .retain(|id, _| jobs.iter().any(|job| job.id == *id));
        Swept {
            reason,
            started_waiting,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;
    use losos_states::State as Progress;

    #[test]
    fn a_finished_ask_waits_for_its_page_and_a_running_one_stays() {
        let mut finished = Finished::default();
        let mut jobs: Vec<Job> = [1, 2]
            .map(|seed| Garden::ask(seed, "tag-losos-tag", "hi"))
            .into();
        jobs[0].state = Progress::Done;
        jobs[1].state = Progress::Running;
        let hour = Duration::from_hours(1);
        let first = finished.sweep(&mut jobs, hour, false);
        assert_eq!(first.started_waiting, 1);
        let later = hour + Sweep::Idle.time();
        assert_eq!(finished.sweep(&mut jobs, later, false).started_waiting, 0);
        assert_eq!(jobs.len(), 2);
        // Under pressure it waits only the compressed time.
        let swept = finished.sweep(&mut jobs, later, true);
        assert_eq!(swept.reason, SweepReason::MemoryPressure);
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].state, Progress::Running);
        assert!(finished.since.is_empty());
    }
}
