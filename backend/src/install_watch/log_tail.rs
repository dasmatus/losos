//! Tails the installer's kept log into the watcher state.

use crate::install_watch::measure::Measure;
use crate::install_watch::state::WatchState;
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
        let mut offset = 0_u64;
        let mut pending: Vec<u8> = Vec::new();
        while !stop.load(Ordering::SeqCst) {
            if file.is_none() {
                if let Ok(opened) = File::open(path) {
                    file = Some(opened);
                    offset = 0;
                }
            }
            if let Some(opened) = file.as_mut() {
                Self::read_new(opened, &mut offset, &mut pending, state);
            }
            std::thread::sleep(Self::poll_interval());
        }
    }

    fn read_new(file: &mut File, offset: &mut u64, pending: &mut Vec<u8>, state: &WatchState) {
        let len = file.metadata().map_or(*offset, |m| m.len());
        if len < *offset {
            *offset = 0;
            pending.clear();
        }
        if len == *offset || file.seek(SeekFrom::Start(*offset)).is_err() {
            return;
        }
        let mut buf = Vec::new();
        if file.read_to_end(&mut buf).is_err() {
            return;
        }
        *offset = (*offset).saturating_add(u64::try_from(buf.len()).unwrap_or(0));
        pending.extend_from_slice(&buf);
        if let Some(measure) = Measure::last_in(&String::from_utf8_lossy(pending)) {
            state.set_measure(measure);
        }
        while let Some(pos) = pending.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=pos).collect();
            let text = String::from_utf8_lossy(&line[..line.len().saturating_sub(1)]);
            state.push_log(Self::last_drawn(&text));
        }
        // What a progress line drew before its latest redraw is of no more use.
        let redraw = pending.iter().rposition(|&byte| byte == b'\r');
        if let Some(at) = redraw.filter(|at| at + 1 < pending.len()) {
            pending.drain(..at);
        }
    }

    /// The text a terminal is left with after a line's carriage returns,
    /// without the notes `script` writes around a command.
    fn last_drawn(line: &str) -> &str {
        line.rsplit('\r')
            .find(|part| !part.is_empty())
            .filter(|text| !text.starts_with("Script started on "))
            .filter(|text| !text.starts_with("Script done on "))
            .unwrap_or_default()
    }
}

impl Drop for LogTailer {
    fn drop(&mut self) {
        self.stop();
    }
}
