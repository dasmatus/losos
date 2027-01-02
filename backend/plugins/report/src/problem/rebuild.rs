//! A rebuild of the system that failed because a service did. The switch
//! ends with an error when any unit is down, and so do the two units around
//! it, so one broken service would otherwise be three problems.

use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

/// The units that change the box's system.
pub struct Rebuild;

impl Rebuild {
    /// Whether `unit` runs a whole rebuild: lososd's (an Apply), or the
    /// nightly update.
    #[must_use]
    pub fn runs_in(unit: &str) -> bool {
        unit.starts_with("losos-rebuild-") || unit == "nixos-upgrade.service"
    }

    /// Whether `unit` is the one `nixos-rebuild` starts for the switch. The
    /// rebuild around it prints everything it says, and decides whether the
    /// change failed.
    #[must_use]
    pub fn switches_in(unit: &str) -> bool {
        unit == "nixos-rebuild-switch-to-configuration.service"
    }

    /// The units that made a rebuild fail, from the lines it printed; none
    /// when it failed for a reason of its own. Only the last list counts:
    /// one before it can name units that came up a moment later.
    #[must_use]
    pub fn stopped_by(printed: &[String]) -> Vec<String> {
        if printed.iter().any(|l| l == "Failed to run activate script") {
            return Vec::new();
        }
        let named = |line: &String| {
            let units = line.strip_prefix("warning: the following units failed: ")?;
            Some(units.split(',').map(|u| u.trim().to_owned()).collect())
        };
        printed.iter().rev().find_map(named).unwrap_or_default()
    }
}

/// What a failed rebuild printed.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(unit), new)]
pub struct RebuildLog {
    unit: String,
    lines: Vec<String>,
}

impl RebuildLog {
    /// The lines from the switch to the new system on. What was downloaded
    /// and built before it says nothing about a service.
    #[must_use]
    pub fn switch(&self) -> &[String] {
        let begins = |l: &String| l.contains(": switching to system configuration ");
        &self.lines[self.lines.iter().position(begins).unwrap_or(0)..]
    }

    /// The report's words for it, the unit named as the report may name it.
    pub(super) fn sentence(unit: &str) -> String {
        format!(
            "The box was changing its system, and **{unit}** failed because of this service.\n\n"
        )
    }
}
