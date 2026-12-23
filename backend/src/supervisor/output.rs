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
mod tests {
    use super::*;

    fn reason(text: &str) -> String {
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        Reason(&lines).line()
    }

    #[test]
    fn the_reason_is_the_error_above_the_command_that_failed() {
        let said = "building the system configuration...\n\
            path \"/etc/nixos\" does not contain a 'flake.nix', searching up\n\
            error: could not find a flake.nix file\n\
            Command 'nix build --print-out-paths' returned non-zero exit status 1.\n";
        assert_eq!(reason(said), "error: could not find a flake.nix file");
    }

    #[test]
    fn a_trace_gives_its_last_error_and_not_its_first_line() {
        let said = "error:\n       … while calling the 'seq' builtin\n\n       \
            error: attribute 'foo' missing\n       at /etc/nixos/flake.nix:3:1:\n\
            Command 'nix build' returned non-zero exit status 1.";
        assert_eq!(reason(said), "error: attribute 'foo' missing");
    }

    #[test]
    fn a_failed_unit_is_named_and_not_its_status() {
        let said = "warning: the following units failed: losos-chat.service\n\
            × losos-chat.service - LosOS Chat\n\
            \x20    Active: failed (Result: exit-code)\n\
            \x20       CPU: 56.469s\n\n\
            Command 'switch-to-configuration switch' returned non-zero exit status 4.";
        assert_eq!(
            reason(said),
            "warning: the following units failed: losos-chat.service"
        );
    }

    #[test]
    fn output_with_no_error_line_gives_the_last_line_that_says_something() {
        let said = "Failed to start losos-chat.service\n\
            Command 'switch-to-configuration switch' returned non-zero exit status 4.\n\n";
        assert_eq!(reason(said), "Failed to start losos-chat.service");
        let alone = "Command 'nix build' returned non-zero exit status 1.";
        assert_eq!(reason(alone), alone);
        assert_eq!(reason(""), "");
    }

    #[test]
    fn only_the_units_own_words_are_read() {
        let args = Journal("losos-rebuild-1-2-3".to_string()).args(Lines::Ending);
        assert!(args.contains(&"_SYSTEMD_UNIT=losos-rebuild-1-2-3.service".to_string()));
        assert!(
            args.iter().all(|arg| !arg.starts_with("--unit")),
            "{args:?}"
        );
    }
}
