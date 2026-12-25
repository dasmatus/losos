//! What a job may ask for.

use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// The bounds no operator setting lifts.
enum Bound {
    Vcpus,
    MemoryMib,
    Seconds,
    Arguments,
    ArgumentBytes,
}

impl Bound {
    fn most(&self) -> u64 {
        match self {
            Self::Vcpus | Self::Arguments => 64,
            Self::MemoryMib => 512 * 1024,
            Self::Seconds => 24 * 3600,
            Self::ArgumentBytes => 32 * 1024,
        }
    }
}

/// A job as a person asks for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set, edit(command), with(vcpu), build)]
#[serde(rename_all = "camelCase")]
pub struct Ask {
    image: String,
    vcpu: u32,
    memory_mib: u32,
    max_seconds: u32,
    /// The program and its arguments; the image's own when empty.
    #[serde(default)]
    command: Vec<String>,
}

/// What the machine's operator lets a job use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(new)]
#[serde(rename_all = "camelCase")]
pub struct Rules {
    /// The images a job may run, each pinned by its digest.
    images: Vec<String>,
    /// The memory one vCPU brings with it, where only vCPU-hours are paid.
    #[serde(default)]
    memory_mib_per_vcpu: Option<u32>,
}

/// Why a job is not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.said())]
pub enum Refusal {
    NoImages,
    Image,
    Vcpu,
    Memory,
    MemoryPerVcpu,
    Seconds,
    Command,
}

impl Refusal {
    /// The reason, for the person who asked.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::NoImages => "no image may run as a job here",
            Self::Image => "image is not on the allow-list",
            Self::Vcpu => "vcpu must be 1..64",
            Self::Memory => "memoryMib must be 1..524288",
            Self::MemoryPerVcpu => "memoryMib is more than this many vCPUs bring",
            Self::Seconds => "maxSeconds must be 1..86400",
            Self::Command => "command has at most 64 arguments and 32 KiB, with no NUL",
        }
    }
}

impl Ask {
    /// Refused unless the image is allowed and the size, the runtime and
    /// the command are in bounds.
    ///
    /// # Errors
    /// The first [`Refusal`] that applies.
    pub fn check(&self, rules: &Rules) -> Result<(), Refusal> {
        if rules.images.is_empty() {
            return Err(Refusal::NoImages);
        }
        if !rules.images.contains(&self.image) {
            return Err(Refusal::Image);
        }
        if !Self::within(self.vcpu, &Bound::Vcpus) {
            return Err(Refusal::Vcpu);
        }
        if !Self::within(self.memory_mib, &Bound::MemoryMib) {
            return Err(Refusal::Memory);
        }
        let most = rules.memory_mib_per_vcpu.unwrap_or(u32::MAX);
        if u64::from(self.memory_mib) > u64::from(self.vcpu) * u64::from(most) {
            return Err(Refusal::MemoryPerVcpu);
        }
        if !Self::within(self.max_seconds, &Bound::Seconds) {
            return Err(Refusal::Seconds);
        }
        if self.command_fits() {
            Ok(())
        } else {
            Err(Refusal::Command)
        }
    }

    /// The vCPU-hours `seconds` of this job use, in whole hours, rounded up.
    #[must_use]
    pub fn vcpu_hours(&self, seconds: u64) -> u64 {
        (u64::from(self.vcpu) * seconds).div_ceil(3600)
    }

    /// The most vCPU-hours this job can use.
    #[must_use]
    pub fn worst_vcpu_hours(&self) -> u64 {
        self.vcpu_hours(u64::from(self.max_seconds))
    }

    fn within(value: u32, bound: &Bound) -> bool {
        value > 0 && u64::from(value) <= bound.most()
    }

    fn command_fits(&self) -> bool {
        let bytes: usize = self.command.iter().map(String::len).sum();
        self.command.len() as u64 <= Bound::Arguments.most()
            && bytes as u64 <= Bound::ArgumentBytes.most()
            && !self.command.iter().any(|word| word.contains('\0'))
    }
}
