//! The install's state and its transitions. Every `now` is the time since
//! the installer started, from the caller's clock.

use super::clock::Clock;
use super::{Ansi, InstallStatus, LogEntry, Measure, StepStatus, WatchSnapshot, WatchStep};
use crate::screen::Step;
use alloc::borrow::ToOwned;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::time::Duration;

/// The state a [`WatchSnapshot`] is taken of.
#[derive(Debug, Clone)]
pub struct Board {
    status: InstallStatus,
    steps: Vec<WatchStep>,
    current_step: usize,
    drives: Vec<String>,
    tpm: bool,
    host_name: String,
    activity: Option<String>,
    network_wait_secs: Option<u64>,
    error: Option<String>,
    rebooting: bool,
    addresses: Vec<String>,
    logs: VecDeque<LogEntry>,
    next_seq: u64,
    clock: Clock,
    measure: Option<Measure>,
}

impl Board {
    #[must_use]
    pub fn new(host_name: String, addresses: Vec<String>) -> Self {
        Self {
            status: InstallStatus::Running,
            steps: Vec::new(),
            current_step: 0,
            drives: Vec::new(),
            tpm: false,
            host_name,
            activity: None,
            network_wait_secs: None,
            error: None,
            rebooting: false,
            addresses,
            logs: VecDeque::new(),
            next_seq: 1,
            clock: Clock::default(),
            measure: None,
        }
    }

    /// How many log lines a snapshot carries.
    fn log_cap() -> usize {
        500
    }

    pub fn set_plan(&mut self, steps: &[Step], drives: Vec<String>, tpm: bool, now: Duration) {
        self.steps = steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                WatchStep::build()
                    .id(format!("step-{index}"))
                    .todo(step.todo().to_owned())
                    .doing(step.doing().to_owned())
                    .status(Self::status_at(index, 0))
                    .elapsed_secs(None)
                    .done()
            })
            .collect();
        self.current_step = 0;
        self.drives = drives;
        self.tpm = tpm;
        self.status = InstallStatus::Running;
        self.clock.plan(now);
        self.measure = None;
        self.error = None;
        self.rebooting = false;
    }

    fn status_at(index: usize, current: usize) -> StepStatus {
        match index.cmp(&current) {
            Ordering::Less => StepStatus::Done,
            Ordering::Equal => StepStatus::Active,
            Ordering::Greater => StepStatus::Pending,
        }
    }

    pub fn update_progress(
        &mut self,
        current: usize,
        activity: Option<String>,
        network_wait_secs: Option<u64>,
        now: Duration,
    ) {
        if self.current_step != current {
            self.measure = None;
        }
        self.current_step = current;
        self.clock.reach(current, now);
        self.activity = activity;
        self.network_wait_secs = network_wait_secs;
        for (index, step) in self.steps.iter_mut().enumerate() {
            step.set_status(Self::status_at(index, current));
        }
    }

    /// Keep a line of the log; none when nothing is left of it.
    pub fn push_log(&mut self, line: &str, now: Duration) -> Option<LogEntry> {
        let clean = Ansi::strip_ansi(line);
        let trimmed = clean.trim_end();
        if trimmed.is_empty() {
            return None;
        }
        let entry = LogEntry::build()
            .seq(self.next_seq)
            .elapsed_secs(self.clock.elapsed(now))
            .line(trimmed.to_owned())
            .done();
        self.next_seq = self.next_seq.saturating_add(1);
        self.logs.push_back(entry.clone());
        while self.logs.len() > Self::log_cap() {
            self.logs.pop_front();
        }
        Some(entry)
    }

    /// Take a reading of the running step's command, and say whether it is
    /// news. One that is complete from the start is the step before's last,
    /// read late.
    pub fn set_measure(&mut self, next: Measure) -> bool {
        let news = self.measure.map_or(!next.is_complete(), |now| {
            now != next && now.gives_way_to(&next)
        });
        if news {
            self.measure = Some(next);
        }
        news
    }

    pub fn mark_succeeded(&mut self, rebooting: bool, now: Duration) {
        self.status = InstallStatus::Succeeded;
        self.clock.end(now);
        self.measure = None;
        self.rebooting = rebooting;
        for step in &mut self.steps {
            step.set_status(StepStatus::Done);
        }
        self.current_step = self.steps.len();
    }

    pub fn mark_failed(&mut self, error: String, now: Duration) {
        self.status = InstallStatus::Failed;
        self.clock.end(now);
        self.error = Some(error);
    }

    #[must_use]
    pub fn snapshot(&self, now: Duration) -> WatchSnapshot {
        let mut steps = self.steps.clone();
        for (index, step) in steps.iter_mut().enumerate() {
            step.set_elapsed_secs(self.clock.step(index, now));
        }
        WatchSnapshot::build()
            .status(self.status.clone())
            .steps(steps)
            .current_step(self.current_step)
            .measure(self.measure)
            .drives(self.drives.clone())
            .tpm(self.tpm)
            .host_name(self.host_name.clone())
            .activity(self.activity.clone())
            .network_wait_secs(self.network_wait_secs)
            .elapsed_secs(self.clock.elapsed(now))
            .error(self.error.clone())
            .rebooting(self.rebooting)
            .addresses(self.addresses.clone())
            .logs(self.logs.iter().cloned().collect())
            .done()
    }
}

#[cfg(test)]
mod tests;
