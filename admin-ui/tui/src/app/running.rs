//! One `losos --json` at work: its events as they come, and a way to stop
//! it from another thread.

use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use crate::commands::Event;

/// Stops the `losos` it came from; a finished one is left alone.
#[derive(Clone)]
pub struct Stop(Arc<Mutex<Child>>);

impl Stop {
    pub fn stop(&self) {
        let mut child = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(child.try_wait(), Ok(None)) {
            let _ = child.kill();
        }
        let _ = child.wait();
    }
}

/// A started `losos`. Iterating it gives its events until it ends.
pub struct Running {
    child: Stop,
    lines: std::io::Lines<BufReader<ChildStdout>>,
}

impl Running {
    /// # Errors
    /// When the program cannot be started.
    pub(super) fn start(command: &mut Command) -> std::io::Result<Running> {
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| std::io::Error::other("no output"))?;
        Ok(Running {
            child: Stop(Arc::new(Mutex::new(child))),
            lines: BufReader::new(stdout).lines(),
        })
    }

    #[must_use]
    pub fn stopper(&self) -> Stop {
        self.child.clone()
    }
}

impl Iterator for Running {
    type Item = Event;

    /// The next event; a line that is none is passed over.
    fn next(&mut self) -> Option<Event> {
        loop {
            let line = self.lines.next()?.ok()?;
            if let Ok(event) = serde_json::from_str(&line) {
                return Some(event);
            }
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.child.stop();
    }
}
