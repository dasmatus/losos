//! The box's memory pressure, and how long a finished ask waits for its
//! page under it. Pressure pauses background work and never drops it.

use core::time::Duration;

/// Whether the box has less than a tenth of its memory available.
/// Deliberately low: it gates background work, not a person's waiting turn.
pub struct Pressure;

impl Pressure {
    /// Read from the text of `/proc/meminfo`. A field that is missing or
    /// unreadable reads as no pressure: the probe is an optional voice.
    #[must_use]
    pub fn in_meminfo(raw: &str) -> bool {
        let field = |name: &str| {
            raw.lines()
                .find(|line| line.starts_with(name))
                .and_then(|line| line.split(':').nth(1))
                .and_then(|value| value.trim().trim_end_matches(" kB").parse::<u64>().ok())
        };
        match (field("MemAvailable"), field("MemTotal")) {
            (Some(available), Some(total)) if total > 0 => available.saturating_mul(10) < total,
            _ => false,
        }
    }
}

/// Why a sweep has reached the threshold it reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepReason {
    InactivityThreshold,
    MemoryPressure,
}

/// The sweep's times, in seconds.
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sweep {
    /// How often the reaper looks.
    Every = 5 * 60,
    /// How long a finished ask waits for its page to read it.
    Idle = 10 * 60,
    /// The least it waits, whatever the pressure.
    Floor = 60,
}

impl Sweep {
    #[must_use]
    pub fn time(self) -> Duration {
        Duration::from_secs(self as u64)
    }

    /// The sweep's own age for finished asks: `idle`, or under pressure the
    /// compressed one, so a sweep can never take a fresh answer from under
    /// the page that reads it.
    #[must_use]
    pub fn threshold(idle: Duration, constrained: bool) -> (Duration, SweepReason) {
        if constrained {
            let compressed = idle.clamp(Self::Floor.time(), Self::Every.time());
            (compressed, SweepReason::MemoryPressure)
        } else {
            (idle, SweepReason::InactivityThreshold)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn less_than_a_tenth_available_is_pressure() {
        let raw = "MemTotal:       4000000 kB\nMemFree: 1 kB\nMemAvailable:    399999 kB\n";
        assert!(Pressure::in_meminfo(raw));
        assert!(!Pressure::in_meminfo(&raw.replace("399999", "400000")));
        for unknown in ["", "MemTotal: 4 kB", "MemTotal: 0 kB\nMemAvailable: 0 kB"] {
            assert!(!Pressure::in_meminfo(unknown), "{unknown}");
        }
    }

    #[test]
    fn the_sweep_says_why() {
        let idle = Sweep::Idle.time();
        assert_eq!(
            Sweep::threshold(idle, true),
            (Sweep::Every.time(), SweepReason::MemoryPressure)
        );
        assert_eq!(
            Sweep::threshold(idle, false),
            (Sweep::Idle.time(), SweepReason::InactivityThreshold)
        );
        // The compressed sweep is capped at the pressure floor, never 0.
        let (low, _) = Sweep::threshold(Duration::from_secs(10), true);
        assert_eq!(low, Sweep::Floor.time());
    }
}
