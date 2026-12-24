//! Who may approve a client: the same two marks Authelia's `losos`
//! authorization policy read. A person held to their own account
//! (`losos-locked`) approves nothing; a person with a second factor
//! (`losos-two-factor`) approves only from a session that passed it.

use crate::rules::Level;
use alloc::format;
use alloc::string::String;
use losos_people_core::group::Group;

/// What the approval page does for a signed-in person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    /// Show the client and the Approve and Deny buttons.
    Allowed,
    /// Refuse: this account may not approve clients.
    Locked,
    /// Send them to the second step first.
    SecondStep,
}

impl Approval {
    /// Decide for a person in `groups` with a session at `level`.
    #[must_use]
    pub fn of(groups: &[String], level: Level) -> Approval {
        if Group::Locked.is_in(groups) {
            return Self::Locked;
        }
        if Group::TwoFactor.is_in(groups) && level < Level::TwoFactor {
            return Self::SecondStep;
        }
        Self::Allowed
    }

    /// Where a one-factor session goes before approving: the sign-in page
    /// with `step=second`, which asks for the second factor and then
    /// returns to `back` (a path on this box).
    #[must_use]
    pub fn second_step(back: &str) -> String {
        format!("/auth/?rd={}&step=second", Self::encoded(back))
    }

    /// Where someone not signed in goes: the sign-in page, then `back`.
    #[must_use]
    pub fn sign_in(back: &str) -> String {
        format!("/auth/?rd={}", Self::encoded(back))
    }

    fn encoded(text: &str) -> String {
        form_urlencoded::byte_serialize(text.as_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Approval, Level};
    use alloc::borrow::ToOwned;
    use alloc::string::String;
    use alloc::vec::Vec;

    fn groups(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn the_marks_decide() {
        let none = groups(&[]);
        assert_eq!(Approval::of(&none, Level::OneFactor), Approval::Allowed);
        let locked = groups(&["losos-locked", "losos-two-factor"]);
        assert_eq!(Approval::of(&locked, Level::TwoFactor), Approval::Locked);
        let two = groups(&["losos-two-factor"]);
        assert_eq!(Approval::of(&two, Level::OneFactor), Approval::SecondStep);
        assert_eq!(Approval::of(&two, Level::TwoFactor), Approval::Allowed);
    }

    #[test]
    fn redirects_carry_the_way_back() {
        assert_eq!(
            Approval::second_step("/auth/device?user_code=BCDFGHJK"),
            "/auth/?rd=%2Fauth%2Fdevice%3Fuser_code%3DBCDFGHJK&step=second"
        );
        assert!(Approval::sign_in("/auth/device").starts_with("/auth/?rd=%2Fauth"));
    }
}
