//! Where the clone is, and what is still to be done with it.

/// Where the clone goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Beside the repositories, until there is a person to own it.
    Waiting,
    /// Under the first person's name.
    Owner,
}

/// Which copies are on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Copies {
    /// One is waiting for an owner.
    pub waiting: bool,
    /// One is under the first person's name; `None` while there is nobody.
    pub owned: Option<bool>,
}

impl Copies {
    /// Where to clone to, or `None` when a copy is there already.
    #[must_use]
    pub fn missing(self) -> Option<Place> {
        match self.owned {
            _ if self.waiting => None,
            Some(true) => None,
            Some(false) => Some(Place::Owner),
            None => Some(Place::Waiting),
        }
    }

    /// Whether the waiting copy is to be moved under its owner's name.
    #[must_use]
    pub fn moves_in(self) -> bool {
        self.waiting && self.owned == Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::{Copies, Place};

    #[test]
    fn one_clone_is_made_and_goes_to_its_owner() {
        let at = |waiting, owned| Copies { waiting, owned };
        assert_eq!(at(false, None).missing(), Some(Place::Waiting));
        assert_eq!(at(false, Some(false)).missing(), Some(Place::Owner));
        assert_eq!(at(false, Some(true)).missing(), None);
        assert_eq!(at(true, None).missing(), None);
        assert_eq!(at(true, Some(false)).missing(), None);
        assert!(at(true, Some(false)).moves_in());
        assert!(!at(true, Some(true)).moves_in());
        assert!(!at(true, None).moves_in());
        assert!(!at(false, Some(false)).moves_in());
    }
}
