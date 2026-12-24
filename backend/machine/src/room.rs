//! The room a machine may take on its box.

use std::path::Path;

use anyhow::{ensure, Context as _};

/// What one new machine needs, against what the box has, in bytes.
pub(crate) struct Room {
    /// The machine's disk as a file, when it is full.
    pub disk: u64,
    /// Free on the box, for anyone but root.
    pub free: u64,
    /// Of this machine's image, already there from an earlier start.
    pub fetched: u64,
}

impl Room {
    /// The free bytes of the filesystem `folder` is on.
    ///
    /// # Errors
    /// The folder is not there.
    pub(crate) fn left(folder: &Path) -> anyhow::Result<u64> {
        let told = rustix::fs::statvfs(folder).context("measuring the box's room")?;
        Ok(told.f_bavail.saturating_mul(told.f_frsize))
    }

    /// See that the download and the whole disk fit beside each other and
    /// leave the box 8 GiB for itself.
    ///
    /// # Errors
    /// They do not fit.
    pub(crate) fn fits(&self) -> anyhow::Result<()> {
        // One that does not fit never runs, so its buyer is paid back.
        let for_the_box = 8 << 30;
        let download = self.disk.saturating_sub(self.fetched);
        let needed = self.disk.saturating_add(download);
        ensure!(
            needed.saturating_add(for_the_box) <= self.free,
            "the box has no room for this machine's disk"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Room;

    #[test]
    fn a_machine_leaves_the_box_room_of_its_own() {
        let gib = |many: u64| many << 30;
        let fits = |free, fetched| {
            let room = Room {
                disk: gib(10),
                free,
                fetched,
            };
            room.fits().is_ok()
        };
        assert!(fits(gib(28), 0));
        assert!(!fits(gib(28) - 1, 0));
        // What an earlier start fetched is not asked for again.
        assert!(fits(gib(24), gib(4)));
        assert!(!fits(gib(17), gib(40)));
    }

    #[test]
    fn the_free_room_is_read_from_the_folder() {
        assert!(Room::left(std::path::Path::new("/no/such/folder")).is_err());
        assert!(Room::left(&std::env::temp_dir()).is_ok());
    }
}
