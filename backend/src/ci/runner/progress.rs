//! A job's log on its way to the daemon: every two seconds while it runs,
//! then what is left of it and the end.

use super::{report, take_chunk, Work};
use crate::ci::net::Report;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

impl Work {
    /// Send the log every two seconds until `done`; set `stop` when the
    /// daemon says the run was cancelled.
    pub(super) fn flusher(
        &self,
        socket: &Path,
        buf: &Arc<Mutex<String>>,
        stop: &Arc<AtomicBool>,
        done: &Arc<AtomicBool>,
    ) -> JoinHandle<()> {
        let (buf, stop, done) = (buf.clone(), stop.clone(), done.clone());
        let socket: PathBuf = socket.to_path_buf();
        let (kind, id) = (self.kind.clone(), self.id.clone());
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
    pub(super) fn report_end(
        &self,
        socket: &Path,
        buf: &Mutex<String>,
        state: &str,
        outputs: &Map<String, Value>,
    ) {
        loop {
            let chunk = take_chunk(buf);
            let last = buf.lock().map_or(true, |left| left.is_empty());
            let end = Report {
                log: chunk,
                state: last.then(|| state.to_string()),
                exit_code: last.then_some(i64::from(state != "success")),
                outputs: last.then(|| outputs.clone()),
            };
            let mut tries = 0;
            while let Err(err) = report(socket, &self.kind, &self.id, &end) {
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
