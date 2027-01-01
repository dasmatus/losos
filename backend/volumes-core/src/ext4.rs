//! Telling an empty volume from one with a filesystem.

use anyhow::{ensure, Context as _};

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

    /// The same of a sealed volume that is not empty, by its first block as
    /// this box opens it. Zeros are a `mkfs.ext4` that was cut short.
    ///
    /// # Errors
    /// It was sealed by another box, or with another recovery code.
    pub fn is_in(opened: &[u8]) -> anyhow::Result<bool> {
        let zeros = opened.iter().all(|byte| *byte == 0);
        let first = if zeros { &[] } else { opened };
        Self::is_on(first).context("this box's recovery code does not open it")
    }
}

#[cfg(test)]
mod tests;
