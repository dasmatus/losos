//! The one file Mason publishes its registry in is a `.zip`.

use alloc::vec::Vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;

/// The most a file may grow to.
enum Most {
    Bytes = 64 << 20,
}

pub struct Zip;

impl Zip {
    /// The file `name` in the archive. The list at an archive's end is read,
    /// since the header before a file may leave its size out.
    #[must_use]
    pub fn file(archive: &[u8], name: &str) -> Option<Vec<u8>> {
        let end = archive.windows(4).rposition(|four| four == b"PK\x05\x06")?;
        let count = Self::number(archive, end + 10, 2)?;
        let mut at = Self::number(archive, end + 16, 4)?;
        for _ in 0..count {
            if archive.get(at..at + 4)? != b"PK\x01\x02" {
                return None;
            }
            let length = Self::number(archive, at + 28, 2)?;
            if archive.get(at + 46..at + 46 + length)? == name.as_bytes() {
                return Self::read(archive, at);
            }
            let after = Self::number(archive, at + 30, 2)? + Self::number(archive, at + 32, 2)?;
            at += 46 + length + after;
        }
        None
    }

    fn read(archive: &[u8], entry: usize) -> Option<Vec<u8>> {
        let method = Self::number(archive, entry + 10, 2)?;
        let size = Self::number(archive, entry + 20, 4)?;
        let header = Self::number(archive, entry + 42, 4)?;
        let skipped =
            Self::number(archive, header + 26, 2)? + Self::number(archive, header + 28, 2)?;
        let start = header + 30 + skipped;
        let bytes = archive.get(start..start.checked_add(size)?)?;
        match method {
            0 => Some(bytes.to_vec()),
            8 => decompress_to_vec_with_limit(bytes, Most::Bytes as usize).ok(),
            _ => None,
        }
    }

    /// The number in the `length` bytes at `at`, the smallest first.
    fn number(archive: &[u8], at: usize, length: usize) -> Option<usize> {
        let bytes = archive.get(at..at.checked_add(length)?)?;
        let sum = |sum: usize, byte: &u8| (sum << 8) | usize::from(*byte);
        Some(bytes.iter().rev().fold(0, sum))
    }
}

#[cfg(test)]
mod tests;
