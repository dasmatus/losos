//! The room a new machine takes on its box before it fetches anything.

/// How many bytes a machine writes, and how many the box keeps beside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    pub whole: u64,
    pub spare: u64,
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
mod tests {
    use super::Room;

    #[test]
    fn a_box_keeps_its_spare_room() {
        let room = Room {
            whole: 100,
            spare: 10,
        };
        assert_eq!((room.ahead(30), room.ahead(101)), (70, 0));
        assert!(room.fits(70, 80) && !room.fits(70, 79));
        assert!(room.fits(0, 10) && !room.fits(0, 9));
        assert!(!room.fits(u64::MAX, u64::MAX - 1));
    }
}
