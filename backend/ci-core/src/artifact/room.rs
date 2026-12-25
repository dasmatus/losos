//! A run's artifacts inside the archive of its later jobs.

use super::{Artifact, Limit};
use alloc::format;
use alloc::string::String;

/// The room a job's archive has left for the run's artifacts.
#[derive(Debug, Clone, Copy)]
pub struct Room {
    used: usize,
}

impl Room {
    /// Beside a commit's archive of `archive` bytes.
    #[must_use]
    pub fn beside(archive: usize) -> Room {
        Room { used: archive }
    }

    /// Where the artifacts land in the archive; the runner moves them out.
    #[must_use]
    pub fn dir() -> &'static str {
        ".losos-artifacts"
    }

    /// The path of the artifact `name` in the archive.
    #[must_use]
    pub fn path(name: &str) -> String {
        format!("{}/{}", Self::dir(), Artifact::file(name))
    }

    /// Whether `size` more bytes and their header stay within
    /// [`Limit::Bytes`].
    #[must_use]
    pub fn fits(&self, size: u64) -> bool {
        usize::try_from(size)
            .ok()
            .and_then(|size| self.used.checked_add(size)?.checked_add(1024))
            .is_some_and(|total| total <= Limit::Bytes.get())
    }

    /// Take that room.
    pub fn take(&mut self, size: usize) {
        self.used += size + 1024;
    }
}

#[cfg(test)]
mod tests {
    use super::{Limit, Room};

    #[test]
    fn artifacts_fit_until_the_archive_is_full() {
        let limit = Limit::Bytes.get() as u64;
        let mut room = Room::beside(1000);
        assert!(room.fits(limit - 1024 - 1000));
        assert!(!room.fits(limit - 1024 - 999));
        assert!(!room.fits(u64::MAX));
        room.take(5000);
        assert!(room.fits(limit - 2 * 1024 - 6000));
        assert!(!room.fits(limit - 2 * 1024 - 5999));
        assert!(!Room::beside(Limit::Bytes.get()).fits(0));
        assert_eq!(Room::path("site"), ".losos-artifacts/site.tar.gz");
    }
}
