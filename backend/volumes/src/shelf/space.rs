//! The disk the copies are on: what they take, and what is left for more.

use std::os::unix::fs::MetadataExt as _;

use super::Shelf;

impl Shelf {
    /// The same, but other boxes' copies leave `hundredths` of the disk free.
    #[must_use]
    pub fn with_reserve(mut self, hundredths: u64) -> Self {
        self.reserve = hundredths;
        self
    }

    /// Free bytes where the copies are kept.
    #[must_use]
    pub fn free(&self) -> u64 {
        rustix::fs::statvfs(&self.root).map_or(0, |disk| disk.f_bavail * disk.f_frsize)
    }

    /// Bytes the copies take on the disk, their journals included.
    #[must_use]
    pub fn used(&self) -> u64 {
        let files = std::fs::read_dir(&self.root).into_iter().flatten();
        let sizes = files.filter_map(|file| Some(file.ok()?.metadata().ok()?.blocks() * 512));
        sizes.sum()
    }

    /// Bytes other boxes' copies may still take. A part of the disk stays
    /// free: a box fills it for itself, and never because of another one.
    pub(crate) fn for_others(&self) -> u64 {
        let disk = rustix::fs::statvfs(&self.root);
        let whole = disk.map_or(0, |disk| disk.f_blocks * disk.f_frsize);
        self.free().saturating_sub(whole / 100 * self.reserve)
    }
}
