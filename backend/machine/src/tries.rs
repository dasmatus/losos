//! How often a machine's disk was begun from an image that had arrived.
//! Swarm starts a machine that ended again after ten seconds, for as long as
//! its order lives, and each start would write the whole disk anew.

use std::path::PathBuf;

use anyhow::{bail, Context as _};

use crate::paths::Paths;

/// The count, kept on the machine's volume until its disk is made.
pub(crate) struct Tries {
    file: PathBuf,
    /// What a start cut short was writing.
    half: [PathBuf; 2],
    /// The download, whole or not.
    arrived: [PathBuf; 2],
}

impl Tries {
    pub(crate) fn of(paths: &Paths) -> Self {
        let fetched = paths.fetched();
        Self {
            file: paths.tries(),
            half: [fetched.with_extension("plain"), paths.draft()],
            arrived: [fetched, paths.fetching()],
        }
    }

    /// See that the image may still be tried, and remove what a start cut
    /// short was writing. One that failed three times is removed itself.
    ///
    /// # Errors
    /// It failed three times.
    pub(crate) fn left(&self) -> anyhow::Result<()> {
        let most = 3;
        Self::remove(&self.half);
        if self.count() < most {
            return Ok(());
        }
        Self::remove(&self.arrived);
        bail!("this image made no disk in {most} tries, so it is not tried again")
    }

    /// Count a try before it writes anything, so one cut short counts too.
    ///
    /// # Errors
    /// The volume cannot be written.
    pub(crate) fn begin(&self) -> anyhow::Result<()> {
        let now = (self.count() + 1).to_string();
        std::fs::write(&self.file, now).context("counting the tries")
    }

    /// The disk is made: forget the tries.
    pub(crate) fn done(&self) {
        let _ = std::fs::remove_file(&self.file);
    }

    fn remove(files: &[PathBuf]) {
        for file in files {
            let _ = std::fs::remove_file(file);
        }
    }

    fn count(&self) -> u32 {
        std::fs::read_to_string(&self.file)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::Tries;
    use crate::paths::Paths;

    #[test]
    fn an_image_gets_three_tries_and_a_made_disk_forgets_them() {
        let folder = std::env::temp_dir().join(format!("losos-tries-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let paths = Paths::on(&folder);
        let tries = Tries::of(&paths);
        std::fs::write(paths.fetched(), "broken").expect("a download");
        for _ in 0..3 {
            std::fs::write(paths.draft(), "half").expect("a draft");
            tries.left().expect("still tried");
            assert!(!paths.draft().exists() && paths.fetched().exists());
            tries.begin().expect("counted");
        }
        let why = tries.left().expect_err("given up").to_string();
        assert!(why.contains("in 3 tries"), "{why}");
        assert!(!paths.fetched().exists());

        tries.done();
        assert!(tries.left().is_ok());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
