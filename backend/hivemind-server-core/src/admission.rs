//! Who may change what a box holds of a person. Only the box recorded as
//! their home sends their head and objects or has them dropped; a shared
//! folder's objects come from any paired box.

use alloc::string::String;
use alloc::vec::Vec;

use crate::role::Role;

/// A person as this box's index has them.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Standing {
    /// `None` when they are not here.
    role: Option<Role>,
    /// The box their head came from.
    home: Option<String>,
}

/// What to do with a head a paired box sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadTaken {
    /// Nothing: the box may not send it.
    No,
    /// Keep it; the box is already recorded as the person's home.
    Known,
    /// Keep it, and record the box as the person's home.
    First,
}

impl Standing {
    /// Whether `peer` is the box recorded as the person's home here.
    fn sent_by_home(&self, peer: &str) -> bool {
        self.home.as_deref() == Some(peer)
    }

    /// Take a head only as a candidate, and only from the recorded home, or
    /// from the first box to name the person while this one is a `standby`.
    #[must_use]
    pub fn takes_head(&self, peer: &str, standby: bool) -> HeadTaken {
        match self.role {
            None if standby => HeadTaken::First,
            Some(Role::Candidate) if self.sent_by_home(peer) => HeadTaken::Known,
            _ => HeadTaken::No,
        }
    }

    /// Objects of a shared folder come from any paired box; a person's
    /// only from the box recorded as their home.
    #[must_use]
    pub fn takes_objects(&self, peer: &str) -> bool {
        self.role == Some(Role::Shared) || self.sent_by_home(peer)
    }

    /// Whether `peer` may have this box delete the person's data.
    #[must_use]
    pub fn takes_drop(&self, peer: &str) -> bool {
        self.role == Some(Role::Candidate) && self.sent_by_home(peer)
    }

    /// The head a paired box is told when it asks: a shared folder's, and
    /// nothing for anyone else.
    #[must_use]
    pub fn told_head(found: Option<(Role, Vec<u8>)>) -> Vec<u8> {
        match found {
            Some((Role::Shared, head)) => head,
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
