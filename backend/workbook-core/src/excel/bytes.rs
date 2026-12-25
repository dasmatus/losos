//! Little-endian numbers out of a file's bytes.

use alloc::string::{String, ToString};

/// Bytes read at an offset, refused when they end too early.
#[derive(Clone, Copy)]
pub struct Le<'a>(pub &'a [u8]);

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
mod tests {
    use super::Le;

    #[test]
    fn numbers_are_little_endian_and_never_cut() {
        let bytes = [1, 2, 0, 0, 0, 0, 0, 0, 9];
        assert_eq!(Le(&bytes).u16(0), Ok(0x0201));
        assert_eq!(Le(&bytes).u32(0), Ok(0x0201));
        assert_eq!(Le(&bytes).u64(1), Ok(0x0900_0000_0000_0002));
        assert_eq!(Le(&bytes).u16(8).unwrap_err(), "truncated BIFF");
    }
}
