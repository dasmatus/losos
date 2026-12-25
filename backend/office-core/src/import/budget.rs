//! What reading one package may cost.

use super::{ImportError, ImportLimits};
use alloc::string::ToString;

/// What an entry of a package is read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// An XML part.
    Part,
    /// A picture.
    Picture,
}

impl Entry {
    /// The most bytes this entry may hold, uncompressed.
    #[must_use]
    pub fn cap(self) -> u64 {
        match self {
            Entry::Part => ImportLimits::part(),
            Entry::Picture => ImportLimits::media(),
        }
    }

    /// Refuse an entry of `size` bytes over its cap.
    /// # Errors
    /// When it is over; the error names `path`.
    pub fn admit(self, path: &str, size: u64) -> Result<(), ImportError> {
        if size <= self.cap() {
            return Ok(());
        }
        Err(match self {
            Entry::Part => ImportError::PartTooLarge(path.to_string()),
            Entry::Picture => ImportError::MediaTooLarge(path.to_string()),
        })
    }
}

/// Running totals for one package.
#[derive(Debug, Default)]
pub struct Budget {
    /// Uncompressed bytes read from the package so far.
    read: u64,
    /// Uncompressed picture bytes selected so far.
    media: u64,
}

impl Budget {
    /// Charge an entry of `len` bytes that were really read, `compressed`
    /// bytes in the package.
    /// # Errors
    /// When the entry or the package expands too far.
    pub fn charge(
        &mut self,
        entry: Entry,
        path: &str,
        len: u64,
        compressed: u64,
    ) -> Result<(), ImportError> {
        entry.admit(path, len)?;
        let most = ImportLimits::ratio().saturating_mul(compressed.max(1));
        if len > ImportLimits::ratio_floor() && len > most {
            return Err(ImportError::SuspiciousRatio(path.to_string()));
        }
        self.read = self.read.saturating_add(len);
        if self.read > ImportLimits::uncompressed() {
            return Err(ImportError::ExpandsTooFar);
        }
        if entry == Entry::Picture {
            self.media = self.media.saturating_add(len);
            if self.media > ImportLimits::media_total() {
                return Err(ImportError::MediaTotalTooLarge);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
