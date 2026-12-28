//! Telling an empty volume from one with a filesystem.

use anyhow::ensure;

/// The filesystem every volume has.
pub struct Ext4;

impl Ext4 {
    /// Whether a volume whose first block is `first` has one yet.
    ///
    /// # Errors
    /// It holds something else, which must not be written over.
    pub fn is_on(first: &[u8]) -> anyhow::Result<bool> {
        // ext4's magic number, in the superblock 1024 bytes in.
        let formatted = first.get(1080..1082) == Some(&[0x53, 0xef]);
        ensure!(formatted || first.is_empty(), "it holds no ext4 filesystem");
        Ok(formatted)
    }
}

#[cfg(test)]
mod tests;
