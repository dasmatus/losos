//! What the box reports: a service that failed, a program that crashed and
//! one the kernel killed because memory ran out.
//!
//! The `problems` plugin finds them in the journal (systemd's own messages
//! about a unit's processes and results, and the kernel's) and keeps each
//! by its fingerprint, so a service that fails every night is one problem
//! seen many times. The report carries what says why: the unit's state, its
//! journal around the time, and what the machine is.
//!
//! A crash leaves no core file on a box: modules/hardening.nix sends cores
//! nowhere, because one of lososd's would hold the admin token. The signal,
//! the unit and the lines before it are what the report has instead.

use crate::{known, Known, Limit, ReportText};
use alloc::{borrow::ToOwned, format, string::String};

mod evidence;
mod sentence;
mod written;
pub use evidence::Evidence;

mod family;
mod kind;
mod rebuild;
pub use kind::Kind;
pub use rebuild::{Rebuild, RebuildLog};

/// How many journal lines a report carries.
pub const JOURNAL_LINES: usize = 200;

/// One problem, as the journal named it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(unit, process, signal, result), copy(kind), build)]
pub struct Problem {
    kind: Kind,
    /// `lososd.service`, when it happened in a unit.
    unit: Option<String>,
    /// The program's name as the kernel had it, `lososd`.
    process: Option<String>,
    /// The signal's name without `SIG`: `SEGV`.
    signal: Option<String>,
    /// systemd's result for a failed unit: `exit-code`, `timeout`, `signal`.
    result: Option<String>,
}

/// Signals that mean the program itself went wrong, by number on `x86_64`
/// and arm64, and by name.
pub const CRASH_SIGNALS: &[(u32, &str)] = &[
    (4, "ILL"),
    (5, "TRAP"),
    (6, "ABRT"),
    (7, "BUS"),
    (8, "FPE"),
    (11, "SEGV"),
    (31, "SYS"),
];

/// The crash signal's name for `status`, which systemd writes as a number
/// (`11`) or a name (`SEGV`, `SIGSEGV`).
#[must_use]
pub fn crash_signal(status: &str) -> Option<&'static str> {
    let status = status.trim();
    let name = status.strip_prefix("SIG").unwrap_or(status);
    CRASH_SIGNALS
        .iter()
        .find(|(n, s)| status.parse::<u32>() == Ok(*n) || name.eq_ignore_ascii_case(s))
        .map(|(_, s)| *s)
}

impl Problem {
    /// What it happened in: the unit, else the program.
    #[must_use]
    pub fn subject(&self) -> &str {
        if self.kind == Kind::StoodStill {
            return "The box";
        }
        self.unit
            .as_deref()
            .or(self.process.as_deref())
            .unwrap_or("A program")
    }

    /// Eight hex digits that name this problem on every box: the unit
    /// without its instance (`losos-app-.service`), numbers taken out.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        let subject = self.family();
        match self.kind {
            Kind::Failed => format!("{subject} {}", self.result.as_deref().unwrap_or("failed"))
                .fingerprint_in("failed"),
            Kind::Crashed => format!("{subject} {}", self.signal.as_deref().unwrap_or(""))
                .fingerprint_in("crashed"),
            Kind::OutOfMemory => subject.fingerprint_in("out of memory"),
            Kind::StoodStill => self.subject().fingerprint_in("stood still"),
        }
    }

    /// The issue's title, the fingerprint at its end.
    #[must_use]
    pub fn title(&self) -> String {
        let subject = self.subject().first_line_within(Limit::Subject.chars());
        let what = match self.kind {
            Kind::Failed => format!("failed ({})", self.result.as_deref().unwrap_or("failed")),
            Kind::Crashed => format!("crashed (SIG{})", self.signal.as_deref().unwrap_or("?")),
            Kind::OutOfMemory => "was killed: out of memory".to_owned(),
            Kind::StoodStill => "stood still".to_owned(),
        };
        format!("{subject} {what} [{}]", self.fingerprint())
    }
}

/// The handbook page for this problem, when it is one the handbook
/// explains: a box that stood still, or a failed unit by its log's last lines.
#[must_use]
pub fn documented(problem: &Problem, evidence: &Evidence) -> Option<Known> {
    if problem.kind == Kind::StoodStill {
        return known::documented(&problem.sentence());
    }
    if problem.kind != Kind::Failed {
        return None;
    }
    let tail = evidence.journal().len().saturating_sub(20);
    let mut text = evidence.journal()[tail..].join("\n");
    text.push('\n');
    text.push_str(problem.result.as_deref().unwrap_or(""));
    known::documented(&text)
}

/// `secs` since the epoch as `2026-10-29 03:00 UTC`.
#[must_use]
pub fn utc(secs: u64) -> String {
    let days = (secs / 86_400).cast_signed();
    let rest = secs % 86_400;
    // Howard Hinnant's days-to-civil.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60
    )
}

#[cfg(test)]
mod tests;
