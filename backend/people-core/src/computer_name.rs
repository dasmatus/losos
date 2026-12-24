//! The name of one of the owner's computers, and what its credentials for
//! LosOS Cloud and LosOS Repos are called.

use alloc::format;
use alloc::string::{String, ToString};

/// The rules for a computer's name.
#[derive(Debug, Clone, Copy)]
pub struct ComputerName;

impl ComputerName {
    /// Longest name, in characters. It ends up in a token's name, which
    /// LosOS Repos caps at 100, and in the owner's list of app passwords.
    #[must_use]
    pub const fn most_chars() -> usize {
        48
    }

    /// The name the client gave its computer, checked: the owner reads it in
    /// two lists, and it goes into a URL path when a stale token is removed.
    ///
    /// # Errors
    /// With a sentence that says why the name is refused.
    pub fn check(name: &str) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("device must name this computer".to_string());
        }
        let most = Self::most_chars();
        if name.chars().count() > most {
            return Err(format!("device must be at most {most} characters"));
        }
        if !name
            .chars()
            .all(|letter| letter.is_alphanumeric() || matches!(letter, ' ' | '.' | '-' | '_'))
        {
            return Err(
                "device may hold letters, digits, spaces, dots, dashes and underscores".to_string(),
            );
        }
        Ok(name.to_string())
    }

    /// What both credentials are called, so the owner recognises them in
    /// LosOS Cloud's Devices and in LosOS Repos's applications.
    #[must_use]
    pub fn credential(device: &str) -> String {
        format!("LosOS on {device}")
    }

    /// Where LosOS Cloud's `WebDAV` tree for `user` starts, below the box's
    /// address (`modules/cloud.nix`).
    #[must_use]
    pub fn dav_path(user: &str) -> String {
        format!("/remote.php/dav/files/{user}/")
    }

    /// Where LosOS Repos starts, below the box's address.
    #[must_use]
    pub const fn repos_path() -> &'static str {
        "/repos/"
    }

    /// The scopes of a computer's LosOS Repos token: clone and push the
    /// owner's repositories, and read who the token belongs to (git's
    /// credential check). Nothing to administer, nothing about others.
    #[must_use]
    pub const fn repos_scopes() -> [&'static str; 2] {
        ["write:repository", "read:user"]
    }
}
