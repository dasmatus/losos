//! Whether a disk holds anything. A PC that installs with nobody there may
//! only take disks that hold nothing at all.

/// What is read of a disk to decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blank {
    /// The bytes at its start and at its end. Every partition table, volume
    /// and file system has something in one of the two.
    Edge = 16 * 1024 * 1024,
}

impl Blank {
    /// Whether these bytes hold nothing: all zero, or all ones, as an erased
    /// flash chip reads. A disk that was wiped otherwise counts as in use.
    #[must_use]
    pub fn is(bytes: &[u8]) -> bool {
        bytes.iter().all(|byte| *byte == 0) || bytes.iter().all(|byte| *byte == 0xff)
    }

    /// Where the bytes at the end of a disk of `size` bytes start.
    #[must_use]
    pub fn tail(size: u64) -> u64 {
        size.saturating_sub(Self::Edge as u64)
    }
}

#[cfg(test)]
mod tests;
