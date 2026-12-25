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
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Copies {
    /// One is waiting for an owner.
    waiting: bool,
    /// One is under the first person's name; `None` while there is nobody.
    owned: Option<bool>,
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
mod tests;
