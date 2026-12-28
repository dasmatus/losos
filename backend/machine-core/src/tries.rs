//! How often a machine's disk was begun from an image that had arrived.
//! Swarm starts a machine that ended again after ten seconds, for as long as
//! its order lives, and each start would write the whole disk anew.

use alloc::string::{String, ToString as _};

use anyhow::bail;

/// The tries so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Count(u32);

impl Count {
    /// Read the file that keeps it; none, or a damaged one, is no try.
    #[must_use]
    pub fn read(kept: Option<&str>) -> Self {
        Self(kept.and_then(|text| text.trim().parse().ok()).unwrap_or(0))
    }

    /// See that the image may still be tried.
    ///
    /// # Errors
    /// It failed three times.
    pub fn left(self) -> anyhow::Result<()> {
        let most = 3;
        if self.0 < most {
            return Ok(());
        }
        bail!("this image made no disk in {most} tries, so it is not tried again")
    }

    /// The file once another try has begun.
    #[must_use]
    pub fn next(self) -> String {
        (self.0 + 1).to_string()
    }
}

#[cfg(test)]
mod tests;
