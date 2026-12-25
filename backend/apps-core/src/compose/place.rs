//! Where an app's stack lives on the box, and what it is called.

use crate::RunAs;
use alloc::{format, string::String};

/// The place of one app's stack: the files it mounts, under its account,
/// and root's copy of what it is deployed from, under `held`.
#[derive(Debug, Clone, Copy)]
pub struct StackPlace<'a> {
    release: &'a str,
}

impl<'a> StackPlace<'a> {
    #[must_use]
    pub fn of(release: &'a str) -> Self {
        Self { release }
    }

    /// The folder of every app's stack.
    #[must_use]
    pub fn root() -> &'static str {
        "/var/lib/losos-stacks"
    }

    /// The folder of the files an app mounts, one folder inside per version.
    #[must_use]
    pub fn mounted(self, run_as: RunAs) -> String {
        format!("{}/{}/{}", Self::root(), run_as.as_str(), self.release)
    }

    /// Root's folder for the stack an app is about to become: the stack file,
    /// its secrets and configs, and the images it needs. The deploy script
    /// (`modules/stacks.nix`) keeps the last one that worked beside it.
    #[must_use]
    pub fn held(self) -> String {
        format!("{}/held/{}/next", Self::root(), self.name())
    }

    /// The stack's name, which prefixes every service's name in the Swarm.
    #[must_use]
    pub fn name(self) -> String {
        format!("app-{}", self.release)
    }
}
