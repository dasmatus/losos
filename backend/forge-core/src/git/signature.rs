//! Who a commit the server makes is by.

use crate::records::User;
use alloc::format;
use alloc::string::String;

/// The author and committer of a commit the server makes itself.
#[derive(Debug, Clone)]
pub struct Signature {
    pub name: String,
    pub email: String,
}

impl Signature {
    /// An account's: its login where it has no full name, and an address at
    /// `localhost` where it has none.
    #[must_use]
    pub fn of(user: &User) -> Signature {
        Signature {
            name: if user.full_name.is_empty() {
                user.login.clone()
            } else {
                user.full_name.clone()
            },
            email: if user.email.is_empty() {
                format!("{}@localhost", user.login.to_lowercase())
            } else {
                user.email.clone()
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
mod tests {
    use super::Signature;
    use crate::records::User;
    use alloc::string::String;

    #[test]
    fn an_account_without_a_name_or_address_signs_with_its_login() {
        let mut user = User {
            id: 1,
            login: "Eva".into(),
            full_name: String::new(),
            email: String::new(),
            is_admin: false,
            created: String::new(),
            is_bot: false,
            matrix_id: None,
        };
        let plain = Signature::of(&user);
        assert_eq!((&*plain.name, &*plain.email), ("Eva", "eva@localhost"));
        user.full_name = "Eva Novak".into();
        user.email = "eva@example.org".into();
        let full = Signature::of(&user);
        assert_eq!(full.environment()[0], ("GIT_AUTHOR_NAME", "Eva Novak"));
        assert_eq!(
            full.environment()[3],
            ("GIT_COMMITTER_EMAIL", "eva@example.org")
        );
    }
}
