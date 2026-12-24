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
mod tests {
    use super::Count;

    #[test]
    fn three_tries_are_counted_and_a_damaged_count_is_none() {
        assert_eq!(Count::read(None), Count::read(Some("x")));
        assert_eq!(Count::read(None).next(), "1");
        assert_eq!(Count::read(Some("2\n")).next(), "3");
        assert!(Count::read(Some("2")).left().is_ok());
        assert!(Count::read(Some("3")).left().is_err());
    }
}
