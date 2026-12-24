//! The room a new machine takes on its box before it fetches anything.

use std::fs::File;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context as _};
use rustix::fs::{fallocate, statvfs, FallocateFlags};

use crate::paths::Paths;

/// The bytes a machine still has to write, taken as one file on its volume.
/// Machines that start together would each count the same free bytes as their
/// own; what one of them holds is not free for the next.
pub(crate) struct Hold {
    folder: PathBuf,
    file: PathBuf,
    whole: u64,
}

impl Hold {
    /// Take `whole` bytes, less what an earlier start has written, and see
    /// that the box keeps `spare` bytes beside them.
    ///
    /// # Errors
    /// The box has no room for that. Nothing stays taken then.
    pub(crate) fn take(paths: &Paths, whole: u64, spare: u64) -> anyhow::Result<Self> {
        let hold = Self {
            folder: paths.volume().into(),
            file: paths.held(),
            whole,
        };
        let open = File::create(&hold.file).context("holding the box's room")?;
        let ahead = hold.ahead()?;
        // Asked first, so the box is not filled to the brim to find out.
        let fits = ahead.saturating_add(spare) <= Self::free(&hold.folder)?
            && (ahead == 0 || fallocate(&open, FallocateFlags::empty(), 0, ahead).is_ok())
            && Self::free(&hold.folder)? >= spare;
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
        Ok(self.whole.saturating_sub(self.written(&self.folder)?))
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
mod tests {
    use super::Hold;
    use crate::paths::Paths;

    #[tokio::test]
    async fn what_is_held_goes_down_as_the_work_writes() {
        let folder = std::env::temp_dir().join(format!("losos-hold-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("layers")).expect("a folder");
        let paths = Paths::on(&folder);
        let held = || std::fs::metadata(paths.held()).map(|file| file.len()).ok();

        std::fs::write(paths.fetching(), [0; 100]).expect("an earlier start's part");
        let taken = Hold::take(&paths, 5000, 0).expect("room");
        assert_eq!(held(), Some(4900));
        let work = async {
            std::fs::write(folder.join("layers/one"), [0; 900])?;
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
            Ok(held())
        };
        assert_eq!(taken.during(work).await.expect("done"), Some(4000));
        drop(taken);
        assert_eq!(held(), None);

        assert!(Hold::take(&paths, 5000, u64::MAX).is_err());
        assert_eq!(held(), None);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
