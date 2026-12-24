//! Random bytes, asked of whoever runs on an operating system.

use core::fmt;

/// A source of random bytes fit for secrets.
pub trait Random {
    /// Fill `bytes` with random bytes.
    ///
    /// # Errors
    /// When the source has none to give.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom>;
}

/// The source gave no random bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoRandom;

impl fmt::Display for NoRandom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no random bytes")
    }
}

impl core::error::Error for NoRandom {}
