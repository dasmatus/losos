//! The groups this box gives a meaning to. A section's own group is
//! `losos-<section>` and comes from the section table.

/// A group with a rule of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// May do everything. The first person lands here.
    Admins,
    /// The person who claimed the box, whose files and repositories are
    /// under the box's own account (`modules/app-sign-in.nix`).
    Owner,
    /// May read every section and change none.
    Viewers,
    /// Has an authenticator app or a passkey, so LosOS Login asks for it.
    TwoFactor,
    /// Held to their own account by a rule of LosOS Login.
    Locked,
    /// Their own account, and no part of the box to change.
    Guests,
    /// The moderation section's group.
    Moderators,
}

impl Group {
    /// The name in the people file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Admins => "losos-admins",
            Self::Owner => "losos-owner",
            Self::Viewers => "losos-viewers",
            Self::TwoFactor => "losos-two-factor",
            Self::Locked => "losos-locked",
            Self::Guests => "losos-guests",
            Self::Moderators => "losos-moderation",
        }
    }

    /// The marks lososd keeps in step itself. Nobody hands them out, and a
    /// change of access keeps them.
    #[must_use]
    pub const fn marks() -> [Group; 2] {
        [Self::TwoFactor, Self::Locked]
    }

    /// Whether `groups` holds this one.
    #[must_use]
    pub fn is_in<Name: AsRef<str>>(self, groups: &[Name]) -> bool {
        groups.iter().any(|group| group.as_ref() == self.name())
    }

    /// Whether `name` is one of [`Group::marks`].
    #[must_use]
    pub fn is_mark(name: &str) -> bool {
        Self::marks().iter().any(|mark| mark.name() == name)
    }

    /// Whether a change of access leaves `group` alone: the owner's mark,
    /// lososd's own marks, and anything without the `losos-` prefix.
    pub(crate) fn outlasts_access(group: &str) -> bool {
        group == Self::Owner.name() || Self::is_mark(group) || !group.starts_with("losos-")
    }
}
