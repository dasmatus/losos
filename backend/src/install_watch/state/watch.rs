//! The lock-protected state and its broadcast methods.

use super::{Board, WatchEvent, WatchSnapshot};
use crate::install_screen::Step;
use crate::install_watch::measure::Measure;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

/// The watcher's state: shared by the installer, the log tailer and HTTP.
pub struct WatchState {
    board: Mutex<Board>,
    began: Instant,
    tx: broadcast::Sender<WatchEvent>,
}

impl WatchState {
    #[must_use]
    pub fn new(host_name: String, addresses: Vec<String>) -> Self {
        let (tx, _) = broadcast::channel(256);
        Self {
            board: Mutex::new(Board::new(host_name, addresses)),
            began: Instant::now(),
            tx,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Board> {
        self.board
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Change the board at the time it is, and send what it is then.
    fn change(&self, change: impl FnOnce(&mut Board, Duration)) {
        let mut board = self.lock();
        let now = self.began.elapsed();
        change(&mut board, now);
        let snapshot = board.snapshot(now);
        drop(board);
        let _ = self.tx.send(WatchEvent::Status(snapshot));
    }

    pub fn set_plan(&self, steps: &[Step], drives: Vec<String>, tpm: bool) {
        self.change(|board, now| board.set_plan(steps, drives, tpm, now));
    }

    pub fn update_progress(
        &self,
        current: usize,
        activity: Option<String>,
        network_wait_secs: Option<u64>,
    ) {
        self.change(|board, now| board.update_progress(current, activity, network_wait_secs, now));
    }

    pub fn push_log(&self, line: &str) {
        let entry = self.lock().push_log(line, self.began.elapsed());
        if let Some(entry) = entry {
            let _ = self.tx.send(WatchEvent::Log(entry));
        }
    }

    /// Take a reading of the running step's command, sent on when it is news.
    pub fn set_measure(&self, next: Measure) {
        let news = self.lock().set_measure(next);
        if news {
            let _ = self.tx.send(WatchEvent::Measure(next));
        }
    }

    pub fn mark_succeeded(&self, rebooting: bool) {
        self.change(|board, now| board.mark_succeeded(rebooting, now));
    }

    pub fn mark_failed(&self, error: String) {
        self.change(|board, now| board.mark_failed(error, now));
    }

    #[must_use]
    pub fn snapshot(&self) -> WatchSnapshot {
        self.lock().snapshot(self.began.elapsed())
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<WatchEvent> {
        self.tx.subscribe()
    }
}
