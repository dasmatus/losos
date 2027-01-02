//! The edge path on disk: the env file the tunnel units read, the marker
//! that says no edge is in reach, and the systemctl calls that make the
//! units follow a change.

use super::atomic_write;
use super::joining::AnswerPath;
use std::path::PathBuf;
use std::process::ExitStatus;

/// What `systemctl` exits with, past success.
#[derive(Clone, Copy)]
enum Exit {
    /// It knows no such unit: a box without the tunnel's units.
    NotLoaded = 5,
}

/// The two files the tunnel units are driven by.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct EdgePathFiles {
    path_file: PathBuf,
    none_file: PathBuf,
}

impl EdgePathFiles {
    /// Write `next` (or the no-edge marker, for `None`) over what was there.
    /// `false` when a file could not be written.
    pub(super) fn write(&self, prev: Option<&str>, had_none: bool, next: Option<&str>) -> bool {
        let mut ok = true;
        if let Some(env) = next {
            if had_none {
                if let Err(error) = std::fs::remove_file(&self.none_file) {
                    tracing::error!(%error, path = %self.none_file.display(), "could not clear the no-edge marker");
                    ok = false;
                }
            }
            if prev != Some(env) {
                if let Err(error) = atomic_write(&self.path_file, env.as_bytes()) {
                    tracing::error!(%error, path = %self.path_file.display(), "could not write the edge path");
                    ok = false;
                }
            }
        } else {
            if !had_none {
                if let Err(error) = atomic_write(&self.none_file, b"") {
                    tracing::error!(%error, path = %self.none_file.display(), "could not write the no-edge marker");
                    ok = false;
                }
            }
            if prev.is_some() {
                let _ = std::fs::remove_file(&self.path_file);
            }
        }
        ok
    }

    /// Whether the units need telling no more. One that is not on this box has
    /// nothing to be told: taking the file back for it would make every scan
    /// write and remove the marker, and its readers would see both.
    fn told(status: ExitStatus) -> bool {
        status.success() || status.code() == Some(Exit::NotLoaded as i32)
    }

    /// Have systemd `verb` the tunnel units; whether it did. What the last
    /// edge said goes first, so that no one takes it for the next one's word.
    fn ask(verb: &str) -> bool {
        AnswerPath::clear();
        let out = std::process::Command::new("systemctl")
            .args([verb, "--no-block"])
            .args(crate::edge::Units::Path.names())
            .output();
        match out {
            Ok(output) if Self::told(output.status) => true,
            Ok(output) => {
                tracing::error!(
                    stderr = %String::from_utf8_lossy(&output.stderr).trim(),
                    "systemctl {verb} of the tunnel units failed"
                );
                false
            }
            Err(error) => {
                tracing::error!(%error, "could not run systemctl for the tunnel units");
                false
            }
        }
    }

    /// Tell the tunnel units to `verb` (restart or stop). A systemctl that
    /// did not finish takes the file back, so the next scan asks again.
    pub(super) fn tell_units(&self, verb: &str, next: Option<&str>) {
        // What is on disk says what the units were told. A systemctl that did
        // not finish (lososd stopped under it, say) leaves the file of a path
        // the units never took, and the next scan would find nothing to do:
        // take it back so that scan asks again.
        if !Self::ask(verb) {
            let undo = if next.is_some() {
                &self.path_file
            } else {
                &self.none_file
            };
            let _ = std::fs::remove_file(undo);
        }
    }

    /// The box links to no edge: stop the units and leave neither file. When
    /// they did not stop, the files stay and the next scan asks again.
    pub(super) fn clear(&self) {
        if Self::ask("stop") {
            let _ = std::fs::remove_file(&self.path_file);
            let _ = std::fs::remove_file(&self.none_file);
        }
    }
}

#[cfg(test)]
mod seen;

#[cfg(test)]
mod tests;
