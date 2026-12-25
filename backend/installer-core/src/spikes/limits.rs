//! When use of memory or the processor counts as a spike.

use alloc::string::String;

/// When use counts as a spike: at or over `percent` for `secs` seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Threshold {
    percent: u64,
    secs: u64,
}

/// The threshold of each resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy)]
pub struct Limits {
    memory: Threshold,
    processor: Threshold,
}

impl Limits {
    /// Memory at 90 % for 3 s, the processor at 95 % for a minute, unless
    /// `LOSOS_SPIKE_{MEMORY,CPU}_{PERCENT,SECS}`, read with `setting`, say
    /// otherwise.
    #[must_use]
    pub fn from_settings(setting: impl Fn(&str) -> Option<String>) -> Self {
        let number = |name: &str, default: u64| {
            setting(name)
                .and_then(|text| text.parse().ok())
                .unwrap_or(default)
        };
        // The medium runs from memory, so a few seconds near the top is
        // already close to a kill; a busy processor is normal while Nix
        // unpacks, so only a long stretch counts.
        Self {
            memory: Threshold {
                percent: number("LOSOS_SPIKE_MEMORY_PERCENT", 90),
                secs: number("LOSOS_SPIKE_MEMORY_SECS", 3),
            },
            processor: Threshold {
                percent: number("LOSOS_SPIKE_CPU_PERCENT", 95),
                secs: number("LOSOS_SPIKE_CPU_SECS", 60),
            },
        }
    }
}

#[cfg(test)]
mod tests;
