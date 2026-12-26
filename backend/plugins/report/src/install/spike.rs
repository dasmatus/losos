//! A resource that ran high while the installer worked.

use crate::ReportText;
use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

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
