//! The owner's password: the rules for a new one, and the wrapper that
//! keeps it out of logs. The rules are `losos-people-core`'s.
//!
//! The password lives in LosOS Login's people file (`crate::people`), which
//! lososd alone writes. `POST /api/setup/claim` sets the first one and
//! `POST /api/set-password` changes it; LosOS Cloud has no password of its
//! own for the owner and believes the person nginx names
//! (`modules/cloud.nix`).
//!
//! One rule holds everywhere a password is handled here: it never appears
//! in an argv. `/proc/<pid>/cmdline` is world-readable, so a password
//! travels as a [`Secret`] beside a request, never inside a command line.

use losos_people_core::account_name::{AccountName, BoxAccount};

pub use losos_people_core::account_errors::{AlreadyClaimed, NotReady};
pub use losos_people_core::password::Secret;

/// The account that holds the owner's files in LosOS Cloud, matching the
/// uid-1000 data domain in `modules/configuration.nix`
/// (`modules/app-sign-in.nix`).
pub const DEFAULT_ADMIN_USER: &str = BoxAccount::NotShared.name();

/// Shortest password this daemon will set.
pub const MIN_PASSWORD_CHARS: usize = Secret::least_chars();

/// [`AccountName::check_cloud_user`].
/// # Errors
/// With a sentence that says why the name is refused.
pub fn validate_user(user: &str) -> Result<&str, String> {
    AccountName::check_cloud_user(user)
}

/// [`Secret::chosen`].
/// # Errors
/// With a sentence that says why the password is refused.
pub fn validate_password(password: &str) -> Result<Secret, String> {
    Secret::chosen(password)
}
