//! A rebuild of the system: the unit that runs it, and how it ended.

use crate::model::RebuildState;
use alloc::format;
use alloc::string::{String, ToString};

mod reason;

pub use reason::Reason;

/// The transient unit a rebuild runs in.
pub struct RebuildUnit;

impl RebuildUnit {
    /// What the unit's name starts with, before the job.
    #[must_use]
    pub fn prefix() -> &'static str {
        "losos-rebuild-"
    }

    /// The unit's name for `job`.
    #[must_use]
    pub fn name(job: &str) -> String {
        format!("{}{job}", Self::prefix())
    }

    /// The `nixos-rebuild` invocation the unit runs.
    ///
    /// `--impure` is load-bearing: only with it does flake.nix read the
    /// box's own `install-target.nix` and `overrides.nix` in `/etc/nixos`,
    /// its drives, unlock mode and settings (modules/updates.nix too).
    #[must_use]
    pub fn command(flake_ref: &str) -> [&str; 5] {
        ["nixos-rebuild", "switch", "--flake", flake_ref, "--impure"]
    }
}

/// How a rebuild ended, as the state file records it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(progress, message), copy(state), edit(state))]
pub struct Outcome {
    /// Done or failed.
    state: RebuildState,
    /// Per cent.
    progress: i64,
    /// One line for the owner.
    message: String,
}

impl Outcome {
    /// The unit ended with `code`. `reason` is [`Reason::line`] of its
    /// output: "exit 1" alone tells nobody which Nix expression blew up.
    #[must_use]
    pub fn exited(code: i32, reason: &str) -> Self {
        match (code, reason) {
            (0, _) => Outcome {
                state: RebuildState::Done,
                progress: 100,
                message: "rebuild complete".to_string(),
            },
            (_, "") => Self::failed(format!("rebuild failed (exit {code})")),
            _ => Self::failed(format!("rebuild failed (exit {code}): {reason}")),
        }
    }

    /// Any other end, told by `message`.
    #[must_use]
    pub fn failed(message: String) -> Self {
        Outcome {
            state: RebuildState::Failed,
            progress: 0,
            message,
        }
    }
}

#[cfg(test)]
mod tests;
