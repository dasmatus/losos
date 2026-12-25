//! Each of the owner's apps as a private repository on LosOS Repos.
//!
//! The rules are `losos_apps_core::app_repo`; the effects are
//! [`crate::losos::Losos`] methods, so [`crate::user_apps::cmd_sync`], which
//! keeps the two sides in step, is tested against the fake with no git.

pub use losos_apps_core::app_repo::{Kept, Meta, Plan, Pushed, RepoName, RepoState, Version};

/// An app of the owner's as its repository sees it.
pub(crate) struct AppVersion;

impl AppVersion {
    pub(crate) fn of(app: &crate::user_apps::UserApp) -> Version<'_> {
        Version::build()
            .name(app.name())
            .summary(app.summary().as_deref())
            .prompt(app.prompt().as_deref())
            .source(app.source())
            .done()
    }
}
