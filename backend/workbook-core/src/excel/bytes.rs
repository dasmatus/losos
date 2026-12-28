//! Little-endian numbers out of a file's bytes.

use alloc::string::{String, ToString};

/// Bytes read at an offset, refused when they end too early.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Le<'a>(&'a [u8]);

impl Le<'_> {
    fn take<const N: usize>(self, at: usize) -> Result<[u8; N], String> {
        self.0
            .get(at..at + N)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(|| "truncated BIFF".to_string())
    }

    /// # Errors
    /// When the bytes end before the number does.
    pub fn u16(self, at: usize) -> Result<u16, String> {
        self.take(at).map(u16::from_le_bytes)
    }

    /// # Errors
    /// When the bytes end before the number does.
    pub fn u32(self, at: usize) -> Result<u32, String> {
        self.take(at).map(u32::from_le_bytes)
    }

    /// # Errors
    /// When the bytes end before the number does.
    pub fn u64(self, at: usize) -> Result<u64, String> {
        self.take(at).map(u64::from_le_bytes)
    }
}

#[cfg(test)]
mod tests;
