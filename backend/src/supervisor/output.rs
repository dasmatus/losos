//! What a rebuild printed, read back from the journal by its unit's name.

use losos_unit_watch::{Systemd, Tail};
use std::process::Command;

/// Where a rebuild's own words are read from, beside [`super::Units`].
pub trait Output: Clone + Send + 'static {
    /// The last line `job` has printed so far; empty when there is none.
    fn last_line(&self, job: &str) -> String;
    /// Why `job` failed, in one line; empty when it printed nothing.
    fn reason(&self, job: &str) -> String;
}

/// How much of a unit's journal is read.
#[derive(Clone, Copy)]
enum Lines {
    /// Enough for the line a page shows while a rebuild runs.
    Latest = 5,
    /// Enough to hold the error above Nix's trace and `nixos-rebuild`'s
    /// closing line.
    Ending = 200,
}

impl Output for Systemd {
    fn last_line(&self, job: &str) -> String {
        Tail::last_line(&Journal(self.unit(job)).read(Lines::Latest))
    }

    fn reason(&self, job: &str) -> String {
        // The unit has only just ended: its last lines may still be on the
        // way from journald to the files `journalctl` reads.
        if let Err(error) = Command::new("journalctl").arg("--sync").status() {
            tracing::warn!(%error, "could not sync the journal");
        }
        Reason(&Journal(self.unit(job)).read(Lines::Ending)).line()
    }
}

/// The journal of one unit, by the unit's name without `.service`.
struct Journal(String);

impl Journal {
    /// `_SYSTEMD_UNIT` rather than `--unit`, which adds what systemd says
    /// about the unit, such as "Main process exited", after its own last line.
    fn args(&self, lines: Lines) -> [String; 5] {
        [
            "--quiet".to_string(),
            "--no-pager".to_string(),
            "--output=cat".to_string(),
            format!("--lines={}", lines as u16),
            format!("_SYSTEMD_UNIT={}.service", self.0),
        ]
    }

    /// The unit's last lines, oldest first. A journal that does not read is
    /// no line: the outcome is recorded all the same.
    fn read(&self, lines: Lines) -> Vec<String> {
        match Command::new("journalctl").args(self.args(lines)).output() {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::to_string)
                .collect(),
            Ok(out) => {
                tracing::warn!(unit = %self.0, status = %out.status, "journalctl failed");
                Vec::new()
            }
            Err(error) => {
                tracing::warn!(unit = %self.0, %error, "journalctl did not start");
                Vec::new()
            }
        }
    }
}

/// The end of a failed rebuild's output.
struct Reason<'a>(&'a [String]);

impl Reason<'_> {
    /// The line naming the units that did not start, else the last `error:`
    /// line that says something, else the last line that is not
    /// `nixos-rebuild` naming the command that failed, else the last.
    fn line(&self) -> String {
        let last = |keep: fn(&str) -> bool| {
            self.0
                .iter()
                .map(|line| line.trim())
                .rfind(|line| !line.is_empty() && keep(line))
                .map(|line| Tail::last_line(&[line.to_string()]))
        };
        last(Self::names_units)
            .or_else(|| last(Self::is_error))
            .or_else(|| last(|line| !Self::is_epilogue(line)))
            .or_else(|| last(|_| true))
            .unwrap_or_default()
    }

    /// The switch prints this, then the whole `systemctl status` of each
    /// unit, whose last line is often no more than `CPU: 56.469s`.
    fn names_units(line: &str) -> bool {
        line.starts_with("warning: the following units failed: ")
    }

    /// Nix opens a trace with a bare `error:` and ends it with the real one.
    fn is_error(line: &str) -> bool {
        line.strip_prefix("error:")
            .is_some_and(|said| !said.trim().is_empty())
    }

    /// `Command 'nix … build …' returned non-zero exit status 1.`
    fn is_epilogue(line: &str) -> bool {
        line.starts_with("Command '") && line.contains("returned non-zero exit status")
    }
}

#[cfg(test)]
mod tests;
