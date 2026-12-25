//! What the installer reports: an install that stopped, and memory or
//! processor use that spiked while it ran.
//!
//! The installer medium runs from memory: the whole live system, the
//! downloads and the build sit in RAM on a box that may have 4 GiB. A spike
//! that comes close to the edge is worth hearing about even when the
//! install finished, because the next box, a little smaller, will not.

use crate::{known, Failure, Known, Limit, LogLines, Report, ReportText, Section, Source, System};
use alloc::{borrow::ToOwned, format, string::String, vec, vec::Vec};
use core::fmt::Write as _;

mod spike;
pub use spike::{Process, Resource, Spike};

/// What the person adds is quoted under this, before the report.
pub const NOTE_HEADING: &str = "From the person installing:";

/// The spikes of a failed install, as its report's section after the
/// System table.
struct WhileItRan<'a>(&'a [Spike]);

impl Section for WhileItRan<'_> {
    fn render(&self, budget: usize) -> String {
        if self.0.is_empty() {
            return String::new();
        }
        format!("\nWhile it ran:\n{}", spikes_section(self.0, budget))
    }
}

/// The handbook page for a failed install, when it explains this one.
#[must_use]
pub fn documented(failure: &Failure) -> Option<Known> {
    let tail = failure.log.len().saturating_sub(20);
    let mut text = failure.message.clone();
    text.push('\n');
    text.push_str(&failure.log[tail..].join("\n"));
    known::documented(&text)
}

fn spikes_section(spikes: &[Spike], budget: usize) -> String {
    let mut out = String::new();
    for spike in spikes {
        let _ = write!(out, "\n- {}", spike.line());
    }
    if !spikes.is_empty() {
        out.push('\n');
    }
    for spike in spikes {
        let mut lines = vec![format!(
            "{} over {}% for {} s, peak {}%, during: {}",
            spike.resource().word(),
            spike.threshold(),
            spike.seconds(),
            spike.peak(),
            spike.step()
        )];
        lines.push(String::new());
        lines.push(format!(
            "{:<24} {:>8} {:>6}",
            "process at the peak", "MiB", "cpu %"
        ));
        for p in spike.top() {
            lines.push(format!(
                "{:<24} {:>8} {:>6}",
                p.name(),
                p.rss_mib(),
                p.cpu_percent()
            ));
        }
        lines.push(String::new());
        lines.push("use each second, in percent:".to_owned());
        for chunk in spike.samples().chunks(20) {
            lines.push(
                chunk
                    .iter()
                    .map(|s| format!("{s:>3}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        out.push_str(&lines.details(
            &format!("{} spike {}", spike.resource().word(), spike.during()),
            budget / spikes.len().max(1),
        ));
    }
    out
}

/// The report for a failed install onto `disks` on `system`: the step, the
/// error, any `spikes`, the tools' output and the boot's warnings in
/// `journal`.
#[must_use]
pub fn failure_report(
    failure: &Failure,
    disks: &str,
    system: &System,
    journal: &[String],
    spikes: &[Spike],
) -> Report {
    failure.report(system, &[("Disks", disks)], &WhileItRan(spikes), journal)
}

/// The report for spikes in an install that finished, or the one spike a
/// person chose; the first spike names it.
#[must_use]
pub fn spike_report(spikes: &[Spike], system: &System, finished: bool) -> Option<Report> {
    let first = spikes.first()?;
    let fingerprint = first.fingerprint();
    let title = format!(
        "Installer: {} use reached {}% {} [{fingerprint}]",
        first.resource().word(),
        first.peak(),
        first.during()
    );
    let mut body = format!(
        "Memory or processor use went over its line while the installer ran. The install {}.\n",
        if finished {
            "finished"
        } else {
            "did not finish"
        }
    );
    body.push_str(&spikes_section(spikes, Limit::Body.chars() / 2));
    body.push('\n');
    body.push_str(&system.table(&[]));
    body.push_str(&Source::Installer.footer(&fingerprint, "spike"));
    Some(Report {
        title: title.redacted(&[]),
        body: body.redacted(&[]),
        fingerprint,
    })
}

#[cfg(test)]
mod tests;
