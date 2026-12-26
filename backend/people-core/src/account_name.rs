//! Which names an account may have.

use alloc::format;
use alloc::string::{String, ToString};

/// Names already taken by the box's own accounts in LosOS Cloud, LosOS
/// Repos and LosOS Chat. A person signing in under one of them would
/// arrive as that account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxAccount {
    /// Holds the owner's files and repositories.
    NotShared,
    /// The storage lent to the mesh.
    Shared,
    /// The storage shared with local gateways.
    KindaShared,
    /// The bot in LosOS Repos.
    Losos,
    /// LosOS Repos's account in chat.
    ReposBot,
}

impl BoxAccount {
    /// Its sign-in name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotShared => "notshared",
            Self::Shared => "shared",
            Self::KindaShared => "kindashared",
            Self::Losos => "losos",
            Self::ReposBot => "losos-repos",
        }
    }

    /// Whether `name` is one of them.
    #[must_use]
    pub fn has(name: &str) -> bool {
        [
            Self::NotShared,
            Self::Shared,
            Self::KindaShared,
            Self::Losos,
            Self::ReposBot,
        ]
        .iter()
        .any(|account| account.name() == name)
    }
}

/// The checks on a name.
#[derive(Debug, Clone, Copy)]
pub struct AccountName;

impl AccountName {
    const fn most_chars() -> usize {
        32
    }

    /// A name LosOS Login and lososd both accept: 1 to 32 characters,
    /// lower-case letters, digits, `.`, `-` and `_`, starting with a letter.
    ///
    /// # Errors
    /// With a sentence that says why the name is refused.
    pub fn check(name: &str) -> Result<&str, String> {
        let most = Self::most_chars();
        // Lower case, so two people cannot differ by case alone.
        let starts_well = name.starts_with(|first: char| first.is_ascii_lowercase());
        let goes_on_well = name.chars().all(|letter| {
            letter.is_ascii_lowercase()
                || letter.is_ascii_digit()
                || matches!(letter, '.' | '-' | '_')
        });
        if name.chars().count() > most || !starts_well || !goes_on_well {
            return Err(format!(
                "a sign-in name is 1 to {most} characters: lower-case letters, digits, \
                 '.', '-' and '_', starting with a letter"
            ));
        }
        if BoxAccount::has(name) {
            return Err(format!(
                "{name} is the name of one of the box's own accounts"
            ));
        }
        Ok(name)
    }

    /// Reject a user name that could be read as a flag, or that could not be
    /// an account name in LosOS Cloud.
    ///
    /// # Errors
    /// With a sentence that says why the name is refused.
    pub fn check_cloud_user(user: &str) -> Result<&str, String> {
        if user.is_empty() {
            return Err("user must not be empty".to_string());
        }
        if user.len() > 64 {
            return Err("user must be at most 64 characters".to_string());
        }
        if user.starts_with('-') {
            return Err(format!(
                "user must not start with '-' ({user:?} would be read as a flag)"
            ));
        }
        if !user
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b'@'))
        {
            return Err(format!(
                "user may only contain letters, digits and . _ - @ (got {user:?})"
            ));
        }
        Ok(user)
    }
}
