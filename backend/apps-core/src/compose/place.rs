//! Where a stack lives on the box, and what it is called.

use crate::RunAs;
use alloc::{format, string::String};

/// The place of one stack: the files it mounts, under its account, and
/// root's copy of what it is deployed from, under `held`.
#[derive(Debug, Clone, Copy)]
pub struct StackPlace<'a> {
    of: &'a str,
    /// It is a service of the Store, and `of` its `ins-…`.
    service: bool,
}

impl<'a> StackPlace<'a> {
    /// The place of the app `release`.
    #[must_use]
    pub fn of(release: &'a str) -> Self {
        Self {
            of: release,
            service: false,
        }
    }

    /// The place of the Store service `id`.
    #[must_use]
    pub fn service(id: &'a str) -> Self {
        Self {
            of: id,
            service: true,
        }
    }

    /// The folder of every app's stack.
    #[must_use]
    pub fn root() -> &'static str {
        "/var/lib/losos-stacks"
    }

    /// The folder of the files it mounts, one folder inside per version. No
    /// app has a dot in its name, so no app shares a service's folder.
    #[must_use]
    pub fn mounted(self, run_as: RunAs) -> String {
        let home = format!("{}/{}", Self::root(), run_as.as_str());
        if self.service {
            format!("{home}/{}.files", self.name())
        } else {
            format!("{home}/{}", self.of)
        }
    }

    /// Root's folder for the stack it is about to become: the stack file,
    /// its secrets and configs, and the images it needs. The deploy script
    /// (`modules/stacks.nix`) keeps the last one that worked beside it.
    #[must_use]
    pub fn held(self) -> String {
        format!("{}/held/{}/next", Self::root(), self.name())
    }

    /// The stack's name, which prefixes every service's name in the Swarm.
    #[must_use]
    pub fn name(self) -> String {
        let kind = if self.service { "store" } else { "app" };
        format!("{kind}-{}", self.of)
    }
}
