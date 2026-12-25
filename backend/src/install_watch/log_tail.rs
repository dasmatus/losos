//! Tails the installer's kept log into the watcher state. What the bytes
//! say is losos-installer-core's [`LogFollow`].

use crate::install_watch::state::WatchState;
use losos_installer_core::watch::LogFollow;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// A background thread that follows a log file until stopped.
pub struct LogTailer {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl LogTailer {
    /// Start tailing `path` into `state`.
    #[must_use]
    pub fn start(path: PathBuf, state: Arc<WatchState>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let join = std::thread::Builder::new()
            .name("install-log-tail".to_owned())
            .spawn(move || Self::tail(&path, state.as_ref(), &flag))
            .ok();
        Self { stop, join }
    }

    fn poll_interval() -> Duration {
        Duration::from_millis(200)
    }

    /// Stop the thread and wait for it to finish.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }

    fn tail(path: &Path, state: &WatchState, stop: &AtomicBool) {
        let mut file: Option<File> = None;
        let mut follow = LogFollow::default();
        while !stop.load(Ordering::SeqCst) {
            if file.is_none() {
                file = File::open(path).ok();
            }
            if let Some(opened) = file.as_mut() {
                Self::read_new(opened, &mut follow, state);
            }
            std::thread::sleep(Self::poll_interval());
        }
    }

    fn read_new(file: &mut File, follow: &mut LogFollow, state: &WatchState) {
        let Ok(meta) = file.metadata() else {
            return;
        };
        let Some(from) = follow.read_from(meta.len()) else {
            return;
        };
        let mut read = Vec::new();
        if file.seek(SeekFrom::Start(from)).is_err() || file.read_to_end(&mut read).is_err() {
            return;
        }
        let news = follow.take(&read);
        if let Some(measure) = news.measure() {
            state.set_measure(measure);
        }
        for line in news.lines() {
            state.push_log(line);
        }
    }
}

impl Drop for LogTailer {
    fn drop(&mut self) {
        self.stop();
    }
}
