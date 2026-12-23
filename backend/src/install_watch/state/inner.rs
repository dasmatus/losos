//! The locked state inside [`super::WatchState`] and how it becomes a snapshot.

use super::clock::Clock;
use super::{InstallStatus, LogEntry, WatchSnapshot, WatchStep};
use crate::install_watch::measure::Measure;
use std::collections::VecDeque;

pub(super) struct Inner {
    pub(super) status: InstallStatus,
    pub(super) steps: Vec<WatchStep>,
    pub(super) current_step: usize,
    pub(super) drives: Vec<String>,
    pub(super) tpm: bool,
    pub(super) host_name: String,
    pub(super) activity: Option<String>,
    pub(super) network_wait_secs: Option<u64>,
    pub(super) error: Option<String>,
    pub(super) rebooting: bool,
    pub(super) addresses: Vec<String>,
    pub(super) logs: VecDeque<LogEntry>,
    pub(super) next_seq: u64,
    pub(super) clock: Clock,
    pub(super) measure: Option<Measure>,
}

impl Inner {
    pub(super) fn snapshot(&self) -> WatchSnapshot {
        let mut steps = self.steps.clone();
        for (index, step) in steps.iter_mut().enumerate() {
            step.elapsed_secs = self.clock.step(index);
        }
        WatchSnapshot {
            status: self.status.clone(),
            steps,
            current_step: self.current_step,
            measure: self.measure,
            drives: self.drives.clone(),
            tpm: self.tpm,
            host_name: self.host_name.clone(),
            activity: self.activity.clone(),
            network_wait_secs: self.network_wait_secs,
            elapsed_secs: self.clock.elapsed(),
            error: self.error.clone(),
            rebooting: self.rebooting,
            addresses: self.addresses.clone(),
            logs: self.logs.iter().cloned().collect(),
        }
    }
}
