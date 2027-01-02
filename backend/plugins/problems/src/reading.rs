//! Asking systemd and the journal about a problem that is already known.

use crate::model::{Kept, Stopped};
use alloc::{borrow::ToOwned, format, string::String, vec::Vec};
use losos_plugin::{exec, Log};
use losos_report::problem::{Evidence, Rebuild, RebuildLog, JOURNAL_LINES};

/// Asking systemd and the journal.
pub(super) struct Reading;

impl Reading {
    /// What `program` prints, when it ends well.
    pub(super) fn run(program: &str, args: &[String]) -> Option<String> {
        match exec::Command::new(program)
            .args(args.iter().map(String::as_str))
            .env("SYSTEMD_COLORS", "0")
            .timeout_ms(20_000)
            .output()
        {
            Ok(out) if out.success() => Some(out.stdout_string()),
            Ok(out) => {
                Log::warn(&format!("{program} failed: {}", out.stderr_last_line()));
                None
            }
            Err(e) => {
                Log::warn(&format!("{program}: {e}"));
                None
            }
        }
    }

    /// The properties of `unit` that say how it is and how it ended.
    fn unit_state(unit: &str, user: bool) -> Vec<String> {
        let mut args = Vec::new();
        if user {
            args.push("--user".to_owned());
        }
        args.extend(
            [
                "show",
                "--no-pager",
                "--property=ActiveState,SubState,Result,ExecMainCode,ExecMainStatus,NRestarts,MemoryPeak,ActiveEnterTimestamp,InactiveEnterTimestamp",
                "--",
                unit,
            ]
            .into_iter()
            .map(str::to_owned),
        );
        Self::run("systemctl", &args)
            .unwrap_or_default()
            .lines()
            .filter(|l| l.split_once('=').is_some_and(|(_, v)| !v.is_empty()))
            .map(str::to_owned)
            .collect()
    }

    /// The journal's lines for `asked`, oldest first.
    fn lines(output: &str, asked: &[String]) -> Vec<String> {
        let mut args: Vec<String> = ["--no-pager", "--quiet", "--no-hostname"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        args.push(format!("--output={output}"));
        args.push(format!("--lines={JOURNAL_LINES}"));
        args.extend_from_slice(asked);
        let told = Self::run("journalctl", &args).unwrap_or_default();
        told.lines().map(str::to_owned).collect()
    }

    /// What goes with a problem: its unit's lines from a few minutes before
    /// it first happened until just after the last time, or the kernel's
    /// around the last time, and the switch of a rebuild it stopped.
    pub(super) fn gather(kept: &Kept) -> Evidence {
        let problem = kept.problem();
        let (first, last) = (kept.first(), kept.last());
        let (of, since, until) = match problem.unit() {
            Some(unit) => (
                format!("--unit={unit}"),
                first.saturating_sub(300),
                last + 30,
            ),
            None => ("--dmesg".to_owned(), last.saturating_sub(60), last + 5),
        };
        let asked = [of, format!("--since=@{since}"), format!("--until=@{until}")];
        let state = problem.unit().as_deref();
        Evidence::build()
            .state(state.map_or_default(|unit| Self::unit_state(unit, false)))
            .journal(Self::lines("short-iso", &asked))
            .count(kept.count())
            .first(first)
            .last(last)
            .rebuild(kept.stopped().as_ref().and_then(Self::rebuild_log))
            .done()
    }

    /// What the processes of one run of a unit printed.
    fn printed(run: &Stopped, output: &str) -> Vec<String> {
        let asked = [format!("_SYSTEMD_INVOCATION_ID={}", run.invocation())];
        Self::lines(output, &asked)
    }

    /// The rebuild's lines, while the journal still holds them.
    fn rebuild_log(run: &Stopped) -> Option<RebuildLog> {
        let lines = Self::printed(run, "short-iso");
        (!lines.is_empty()).then(|| RebuildLog::new(run.unit().clone(), lines))
    }

    /// The units that made the rebuild `run` fail. It may have ended a
    /// moment ago, with its last lines still on their way to the journal.
    pub(super) fn stopped_by(run: &Stopped) -> Vec<String> {
        Self::run("journalctl", &["--sync".to_owned()]);
        Rebuild::stopped_by(&Self::printed(run, "cat"))
    }
}
