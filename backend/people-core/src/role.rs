//! Roles: names for bundles of the groups `backend/sections.json` already
//! reads. A role decides no access of its own; it is the set of groups it
//! puts a person in ([`crate::role_groups`]).

use alloc::string::{String, ToString};

use serde::{Deserialize, Serialize};

use crate::group::Group;

/// What a person is on this box, in rank order: a guest lowest, the owner
/// highest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Their own account and nothing more. Reads what anyone signed in reads
    /// and changes only what the section table's `guests` list names.
    Guest,
    /// The parts of the box they were given.
    Member,
    /// The moderation section, beside whatever other parts they have.
    Moderator,
    Admin,
    /// Given by the claim, never handed out.
    Owner,
}

impl Role {
    /// The word for it in the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Role::Guest => "guest",
            Role::Member => "member",
            Role::Moderator => "moderator",
            Role::Admin => "admin",
            Role::Owner => "owner",
        }
    }

    /// Whether someone of this role may mute, suspend or hide the words of
    /// someone of `target`'s: an administrator anyone but the owner, a
    /// moderator members and guests. Nobody acts on themselves; the caller
    /// checks that by name.
    #[must_use]
    pub fn may_moderate(self, target: Role) -> bool {
        match self {
            Role::Owner | Role::Admin => target != Role::Owner,
            Role::Moderator => target <= Role::Member,
            Role::Member | Role::Guest => false,
        }
    }
}

/// A person's role, and the custom role they hold, if any.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(custom), copy(role))]
pub struct Standing {
    role: Role,
    custom: Option<String>,
}

impl Standing {
    /// What `groups` add up to.
    #[must_use]
    pub fn of(groups: &[String]) -> Standing {
        let role = if Group::Owner.is_in(groups) {
            Role::Owner
        } else if Group::Admins.is_in(groups) {
            Role::Admin
        } else if Group::Guests.is_in(groups) {
            Role::Guest
        } else if Group::Moderators.is_in(groups) {
            Role::Moderator
        } else {
            Role::Member
        };
        let custom = Group::custom_role(groups)
            .filter(|_| matches!(role, Role::Member | Role::Moderator))
            .map(ToString::to_string);
        Standing { role, custom }
    }
}
