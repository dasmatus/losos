//! The lock-protected state and its broadcast methods.

use super::clock::Clock;
use super::inner::Inner;
use super::{Ansi, InstallStatus, LogEntry, StepStatus, WatchEvent, WatchSnapshot, WatchStep};
use crate::install_screen::Step;
use crate::install_watch::measure::Measure;
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use tokio::sync::broadcast;

#[repr(u32)]
enum Cap {
    Log = 500,
    Channel = 256,
}

/// The watcher's state: shared by the installer, the log tailer and HTTP.
pub struct WatchState {
    inner: Mutex<Inner>,
    tx: broadcast::Sender<WatchEvent>,
}

impl WatchState {
    #[must_use]
    pub fn new(host_name: String, addresses: Vec<String>) -> Self {
        let (tx, _) = broadcast::channel(Cap::Channel as usize);
        Self {
            inner: Mutex::new(Inner {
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
                clock: Clock::new(),
                measure: None,
            }),
            tx,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn emit_status(&self, snapshot: WatchSnapshot) {
        let _ = self.tx.send(WatchEvent::Status(snapshot));
    }

    pub fn set_plan(&self, steps: &[Step], drives: Vec<String>, tpm: bool) {
        let mut inner = self.lock();
        inner.steps = steps
            .iter()
            .enumerate()
            .map(|(index, step)| WatchStep {
                id: format!("step-{index}"),
                todo: step.todo.to_owned(),
                doing: step.doing.to_owned(),
                status: if index == 0 {
                    StepStatus::Active
                } else {
                    StepStatus::Pending
                },
                elapsed_secs: None,
            })
            .collect();
        inner.current_step = 0;
        inner.drives = drives;
        inner.tpm = tpm;
        inner.status = InstallStatus::Running;
        inner.clock.plan();
        inner.measure = None;
        inner.error = None;
        inner.rebooting = false;
        let snapshot = inner.snapshot();
        drop(inner);
        self.emit_status(snapshot);
    }

    pub fn update_progress(
        &self,
        current: usize,
        activity: Option<String>,
        network_wait_secs: Option<u64>,
    ) {
        let mut inner = self.lock();
        if inner.current_step != current {
            inner.measure = None;
        }
        inner.current_step = current;
        inner.clock.reach(current);
        inner.activity = activity;
        inner.network_wait_secs = network_wait_secs;
        for (index, step) in inner.steps.iter_mut().enumerate() {
            step.status = match index.cmp(&current) {
                std::cmp::Ordering::Less => StepStatus::Done,
                std::cmp::Ordering::Equal => StepStatus::Active,
                std::cmp::Ordering::Greater => StepStatus::Pending,
            };
        }
        let snapshot = inner.snapshot();
        drop(inner);
        self.emit_status(snapshot);
    }

    pub fn push_log(&self, line: &str) {
        let clean = Ansi::strip_ansi(line);
        let trimmed = clean.trim_end();
        if trimmed.is_empty() {
            return;
        }
        let entry = {
            let mut inner = self.lock();
            let entry = LogEntry {
                seq: inner.next_seq,
                elapsed_secs: inner.clock.elapsed(),
                line: trimmed.to_owned(),
            };
            inner.next_seq = inner.next_seq.saturating_add(1);
            inner.logs.push_back(entry.clone());
            while inner.logs.len() > Cap::Log as usize {
                inner.logs.pop_front();
            }
            entry
        };
        let _ = self.tx.send(WatchEvent::Log(entry));
    }

    /// Take a reading of the running step's command. One that is complete
    /// from the start is the step before's last, read late.
    pub fn set_measure(&self, next: Measure) {
        let mut inner = self.lock();
        let news = inner.measure.map_or(!next.is_complete(), |now| {
            now != next && now.gives_way_to(&next)
        });
        if !news {
            return;
        }
        inner.measure = Some(next);
        drop(inner);
        let _ = self.tx.send(WatchEvent::Measure(next));
    }

    pub fn mark_succeeded(&self, rebooting: bool) {
        let mut inner = self.lock();
        inner.status = InstallStatus::Succeeded;
        inner.clock.end();
        inner.measure = None;
        inner.rebooting = rebooting;
        for step in &mut inner.steps {
            step.status = StepStatus::Done;
        }
        inner.current_step = inner.steps.len();
        let snapshot = inner.snapshot();
        drop(inner);
        self.emit_status(snapshot);
    }

    pub fn mark_failed(&self, error: String) {
        let mut inner = self.lock();
        inner.status = InstallStatus::Failed;
        inner.clock.end();
        inner.error = Some(error);
        let snapshot = inner.snapshot();
        drop(inner);
        self.emit_status(snapshot);
    }

    #[must_use]
    pub fn snapshot(&self) -> WatchSnapshot {
        self.lock().snapshot()
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<WatchEvent> {
        self.tx.subscribe()
    }
}
