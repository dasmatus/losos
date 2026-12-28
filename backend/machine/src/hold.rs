//! The room a new machine takes on its box before it fetches anything.

use std::fs::File;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context as _};
use losos_machine_core::{Paths, Room};
use rustix::fs::{fallocate, statvfs, FallocateFlags};

/// The bytes a machine still has to write, taken as one file on its volume.
/// Machines that start together would each count the same free bytes as their
/// own; what one of them holds is not free for the next.
pub(crate) struct Hold {
    folder: PathBuf,
    file: PathBuf,
    room: Room,
}

impl Hold {
    /// Take the whole room, less what an earlier start has written, and see
    /// that the box keeps the spare bytes beside it.
    ///
    /// # Errors
    /// The box has no room for that. Nothing stays taken then.
    pub(crate) fn take(paths: &Paths, room: Room) -> anyhow::Result<Self> {
        let hold = Self {
            folder: paths.volume().into(),
            file: paths.held().into(),
            room,
        };
        let open = File::create(&hold.file).context("holding the box's room")?;
        let ahead = hold.ahead()?;
        // Asked first, so the box is not filled to the brim to find out.
        let fits = room.fits(ahead, Self::free(&hold.folder)?)
            && (ahead == 0 || fallocate(&open, FallocateFlags::empty(), 0, ahead).is_ok())
            && room.fits(0, Self::free(&hold.folder)?);
        if !fits {
            bail!("the box has no room for this machine's disk");
        }
        Ok(hold)
    }

    /// Do `work`, giving back as much as it writes while it runs.
    ///
    /// # Errors
    /// The work fails, or the volume cannot be read.
    pub(crate) async fn during<T>(
        &self,
        work: impl Future<Output = anyhow::Result<T>>,
    ) -> anyhow::Result<T> {
        let mut work = std::pin::pin!(work);
        let mut beat = tokio::time::interval(Duration::from_millis(500));
        loop {
            tokio::select! {
                done = &mut work => return done,
                _ = beat.tick() => self.shrink()?,
            }
        }
    }

    fn shrink(&self) -> anyhow::Result<()> {
        let ahead = self.ahead()?;
        let open = File::options().write(true).open(&self.file)?;
        if ahead < open.metadata()?.len() {
            open.set_len(ahead).context("giving back the box's room")?;
        }
        Ok(())
    }

    /// What is still to be written.
    fn ahead(&self) -> anyhow::Result<u64> {
        Ok(self.room.ahead(self.written(&self.folder)?))
    }

    fn written(&self, folder: &Path) -> anyhow::Result<u64> {
        let mut sum = 0;
        for entry in std::fs::read_dir(folder).context("reading the volume")? {
            let path = entry?.path();
            // Files come and go while the work runs.
            let Ok(told) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if told.is_dir() {
                sum += self.written(&path).unwrap_or(0);
            } else if path != self.file {
                sum += told.len();
            }
        }
        Ok(sum)
    }

    fn free(folder: &Path) -> anyhow::Result<u64> {
        let told = statvfs(folder).context("measuring the box's room")?;
        Ok(told.f_bavail.saturating_mul(told.f_frsize))
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

#[cfg(test)]
mod tests;
