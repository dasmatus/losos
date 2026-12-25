//! The numbers both ends keep to.

use core::time::Duration;

/// Sizes in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Limit {
    /// The longest path.
    Path = 4096,
    /// The door's one line of JSON.
    Line = 16_384,
    /// A file is compared and sent in blocks of this size.
    Block = 65_536,
    /// Frames that wait until a file has come once more.
    Held = 33_554_432,
    /// What the other end may make this one remember: answers it does not
    /// take, or what it says it has in a folder.
    Asked = 134_217_728,
    /// How far all sinks together may be behind before the other end waits.
    Behind = 4_194_304,
    /// The longest body of a frame.
    Frame = 1_048_576,
}

impl Limit {
    /// The number of bytes.
    #[must_use]
    pub fn bytes(self) -> usize {
        self as usize
    }
}

/// How long to wait for something, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum Wait {
    /// For a file that is being written to come to rest.
    Rest = 100,
    /// For processes to end after they were asked to.
    Ending = 3_000,
    /// For a box to prove itself.
    Proof = 5_000,
    /// Between two signs of life.
    Beat = 20_000,
    /// Without any sign of life, until the other end counts as lost.
    Lost = 120_000,
}

impl Wait {
    /// The same as a duration.
    #[must_use]
    pub fn long(self) -> Duration {
        Duration::from_millis(self as u64)
    }
}
