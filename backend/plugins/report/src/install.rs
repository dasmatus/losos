//! What the installer reports: an install that stopped, and memory or
//! processor use that spiked while it ran.
//!
//! The installer medium runs from memory: the whole live system, the
//! downloads and the build sit in RAM on a box that may have 4 GiB. A spike
//! that comes close to the edge is worth hearing about even when the
//! install finished, because the next box, a little smaller, will not.

use crate::{known, Failure, Known, Limit, LogLines, Report, ReportText, Section, Source, System};
use std::fmt::Write as _;

/// What the person adds is quoted under this, before the report.
pub const NOTE_HEADING: &str = "From the person installing:";

/// Memory or processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Memory,
    Cpu,
}

impl Resource {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Resource::Memory => "memory",
            Resource::Cpu => "processor",
        }
    }
}

/// One process at the spike's peak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub name: String,
    /// Resident memory, in MiB.
    pub rss_mib: u64,
    /// Share of one core over the last second, in percent.
    pub cpu_percent: u64,
}

/// A stretch of time when use stayed at or over the threshold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spike {
    pub resource: Resource,
    /// The highest use seen, in percent of the machine's.
    pub peak: u64,
    /// The threshold it crossed, in percent.
    pub threshold: u64,
    /// How long it stayed over, in seconds.
    pub seconds: u64,
    /// The install's step at the peak.
    pub step: String,
    /// The biggest processes at the peak, the biggest first.
    pub top: Vec<Process>,
    /// Use once a second while it lasted, in percent, at most a few hundred.
    pub samples: Vec<u64>,
}

impl Spike {
    /// One line for the screen: "Memory reached 96% while Installing the system."
    #[must_use]
    pub fn line(&self) -> String {
        let what = match self.resource {
            Resource::Memory => "Memory use",
            Resource::Cpu => "Processor use",
        };
        format!(
            "{what} reached {}% for {} s {}.",
            self.peak,
            self.seconds,
            self.during()
        )
    }

    /// "while installing the system", or "before the first step" for a
    /// spike that started before the install named one.
    #[must_use]
    pub fn during(&self) -> String {
        if self.step.is_empty() {
            "before the first step".to_owned()
        } else {
            format!("while {}", self.step.lower_first())
        }
    }

    /// Same resource, same step: the same spike on every machine.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        self.step
            .fingerprint_in(&format!("spike {}", self.resource.word()))
    }
}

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
            spike.resource.word(),
            spike.threshold,
            spike.seconds,
            spike.peak,
            spike.step
        )];
        lines.push(String::new());
        lines.push(format!(
            "{:<24} {:>8} {:>6}",
            "process at the peak", "MiB", "cpu %"
        ));
        for p in &spike.top {
            lines.push(format!(
                "{:<24} {:>8} {:>6}",
                p.name, p.rss_mib, p.cpu_percent
            ));
        }
        lines.push(String::new());
        lines.push("use each second, in percent:".to_owned());
        for chunk in spike.samples.chunks(20) {
            lines.push(
                chunk
                    .iter()
                    .map(|s| format!("{s:>3}"))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        out.push_str(&lines.details(
            &format!("{} spike {}", spike.resource.word(), spike.during()),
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
        first.resource.word(),
        first.peak,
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
