//! The locked state inside [`super::WatchState`] and how it becomes a snapshot.

use super::{InstallStatus, LogEntry, StepStatus, WatchSnapshot, WatchStep};
use std::collections::VecDeque;
use std::time::Instant;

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
    pub(super) started: Instant,
    pub(super) succeeded: bool,
}

impl Inner {
    pub(super) fn snapshot(&self) -> WatchSnapshot {
        let done = self
            .steps
            .iter()
            .filter(|step| step.status == StepStatus::Done)
            .count();
        let active = self
            .steps
            .iter()
            .filter(|step| step.status == StepStatus::Active)
            .count();
        let percent = if self.succeeded {
            100
        } else if self.steps.is_empty() {
            0
        } else {
            let value = (done.saturating_mul(100) + active.saturating_mul(50)) / self.steps.len();
            u8::try_from(value.min(99)).unwrap_or(99)
        };
        WatchSnapshot {
            status: self.status.clone(),
            steps: self.steps.clone(),
            current_step: self.current_step,
            progress_percent: percent,
            drives: self.drives.clone(),
            tpm: self.tpm,
            host_name: self.host_name.clone(),
            activity: self.activity.clone(),
            network_wait_secs: self.network_wait_secs,
            elapsed_secs: self.started.elapsed().as_secs(),
            error: self.error.clone(),
            rebooting: self.rebooting,
            addresses: self.addresses.clone(),
            logs: self.logs.iter().cloned().collect(),
        }
    }
}
