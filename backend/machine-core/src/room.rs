//! The room a new machine takes on its box before it fetches anything.

/// How many bytes a machine writes, and how many the box keeps beside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(whole), new)]
pub struct Room {
    whole: u64,
    spare: u64,
}

impl Room {
    /// What is still to be written, once `written` bytes are.
    #[must_use]
    pub fn ahead(self, written: u64) -> u64 {
        self.whole.saturating_sub(written)
    }

    /// Whether `ahead` bytes fit in `free` with the spare ones beside them.
    #[must_use]
    pub fn fits(self, ahead: u64, free: u64) -> bool {
        ahead.saturating_add(self.spare) <= free
    }
}

#[cfg(test)]
mod tests;
