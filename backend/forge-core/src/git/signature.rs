//! Who a commit the server makes is by.

use crate::records::User;
use alloc::format;
use alloc::string::String;

/// The author and committer of a commit the server makes itself.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, set(email), new)]
pub struct Signature {
    name: String,
    email: String,
}

impl Signature {
    /// An account's: its login where it has no full name, and an address at
    /// `localhost` where it has none.
    #[must_use]
    pub fn of(user: &User) -> Signature {
        Signature {
            name: if user.full_name().is_empty() {
                user.login().clone()
            } else {
                user.full_name().clone()
            },
            email: if user.email().is_empty() {
                format!("{}@localhost", user.login().to_lowercase())
            } else {
                user.email().clone()
            },
        }
    }

    /// The environment `git commit-tree` reads them from.
    #[must_use]
    pub fn environment(&self) -> [(&'static str, &str); 4] {
        [
            ("GIT_AUTHOR_NAME", self.name.as_str()),
            ("GIT_AUTHOR_EMAIL", self.email.as_str()),
            ("GIT_COMMITTER_NAME", self.name.as_str()),
            ("GIT_COMMITTER_EMAIL", self.email.as_str()),
        ]
    }
}

#[cfg(test)]
mod tests;
