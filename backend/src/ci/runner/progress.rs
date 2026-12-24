//! A job's log on its way to the daemon: every two seconds while it runs,
//! then what is left of it and the end.

use super::{report, take_chunk, Work};
use crate::ci::net::Report;
use losos_states::State;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// The reports about one job.
#[derive(Clone, Copy)]
pub(super) struct Progress<'a> {
    pub(super) work: &'a Work,
    /// The daemon's.
    pub(super) socket: &'a Path,
}

impl Progress<'_> {
    /// Send the log every two seconds until `done`; set `stop` when the
    /// daemon says the run was cancelled.
    pub(super) fn flusher(
        self,
        buf: &Arc<Mutex<String>>,
        stop: &Arc<AtomicBool>,
        done: &Arc<AtomicBool>,
    ) -> JoinHandle<()> {
        let (buf, stop, done) = (buf.clone(), stop.clone(), done.clone());
        let socket: PathBuf = self.socket.to_path_buf();
        let (kind, id) = (self.work.kind.clone(), self.work.id.clone());
        std::thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
                let sent = Report {
                    log: take_chunk(&buf),
                    ..Report::default()
                };
                match report(&socket, &kind, &id, &sent) {
                    Ok(true) => stop.store(true, Ordering::Relaxed),
                    Ok(false) => {}
                    Err(err) => tracing::warn!("reporting the log: {err:#}"),
                }
            }
        })
    }

    /// What is left of the log, then the end, each report tried ten times.
    pub(super) fn end(self, buf: &Mutex<String>, state: State, outputs: &Map<String, Value>) {
        loop {
            let chunk = take_chunk(buf);
            let last = buf.lock().map_or(true, |left| left.is_empty());
            let end = Report {
                log: chunk,
                state: last.then_some(state),
                exit_code: last.then_some(i64::from(state != State::Success)),
                outputs: last.then(|| outputs.clone()),
            };
            let mut tries = 0;
            while let Err(err) = report(self.socket, &self.work.kind, &self.work.id, &end) {
                tries += 1;
                tracing::warn!("reporting the end: {err:#}");
                if tries >= 10 {
                    break;
                }
                std::thread::sleep(Duration::from_secs(3));
            }
            if last {
                break;
            }
        }
    }
}
