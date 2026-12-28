//! The names of repositories and people as a chat room's rules take them.

use alloc::format;
use alloc::string::{String, ToString};

/// How names of LosOS Repos appear in chat.
pub struct RoomNames;

impl RoomNames {
    /// A name LosOS Repos uses for an account or a repository: what may
    /// travel in its paths.
    #[must_use]
    pub fn is_plain(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 100
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    }

    /// The key a repository's room is remembered under.
    #[must_use]
    pub fn key(owner: &str, repo: &str) -> String {
        format!("{owner}/{repo}")
    }

    /// A LosOS Repos login as a chat address: `eva@kitchenbox.local`,
    /// someone of another box, is `@eva:kitchenbox.local`; `owner_account`
    /// is the box owner's (`notshared`), shown as `owner`; anyone else is on
    /// this server.
    #[must_use]
    pub fn address(login: &str, server: &str, owner_account: &str, owner: &str) -> String {
        if let Some((name, home)) = login.split_once('@') {
            return format!("@{name}:{home}");
        }
        if login == owner_account && !owner.is_empty() {
            return owner.to_string();
        }
        format!("@{login}:{server}")
    }
}

#[cfg(test)]
mod tests;
