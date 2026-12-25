//! Matrix user IDs of this box's people, `@<name>:<server>`.

use alloc::format;
use alloc::string::String;

/// A Matrix user ID of a sign-in name on this box.
#[derive(Debug, Clone, Copy)]
pub struct UserId;

impl UserId {
    /// The user ID of `name` on `server_name`.
    #[must_use]
    pub fn of(name: &str, server_name: &str) -> String {
        format!("@{name}:{server_name}")
    }

    /// The sign-in name in a user ID of `server_name`'s; `None` for
    /// someone of another server.
    #[must_use]
    pub fn name_on<'a>(user_id: &'a str, server_name: &str) -> Option<&'a str> {
        user_id
            .strip_prefix('@')?
            .strip_suffix(server_name)?
            .strip_suffix(':')
    }

    /// The part before the colon, of any server's user ID or of a bare name.
    #[must_use]
    pub fn local(user_id: &str) -> &str {
        let id = user_id.strip_prefix('@');
        id.and_then(|rest| rest.split(':').next())
            .unwrap_or(user_id)
    }
}

#[cfg(test)]
mod tests {
    use super::UserId;

    #[test]
    fn a_user_id_gives_its_name_back_on_its_own_server_only() {
        let eva = UserId::of("eva", "mattbox.local");
        assert_eq!(eva, "@eva:mattbox.local");
        assert_eq!(UserId::name_on(&eva, "mattbox.local"), Some("eva"));
        assert_eq!(UserId::name_on(&eva, "box.local"), None);
        assert_eq!(UserId::name_on("eva:mattbox.local", "mattbox.local"), None);
        assert_eq!(UserId::local(&eva), "eva");
        assert_eq!(UserId::local("eva"), "eva");
    }
}
