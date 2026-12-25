//! What an app job does, and the unit it runs in.

use alloc::{format, string::String};

/// What a job does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Install,
    Remove,
}

impl Action {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Install => "install",
            Action::Remove => "remove",
        }
    }

    /// The transient unit a job runs in. One per app, so a second job for the
    /// same app cannot start while the first runs.
    #[must_use]
    pub fn unit(release: &str) -> String {
        format!("losos-app-{release}.service")
    }
}
