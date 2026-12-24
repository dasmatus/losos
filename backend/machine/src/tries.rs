//! The file that counts how often a machine's disk was begun ([`Count`]).

use anyhow::Context as _;
use losos_machine_core::{Count, Paths};

/// The count, kept on the machine's volume until its disk is made.
pub(crate) struct Tries<'a> {
    pub paths: &'a Paths,
}

impl Tries<'_> {
    /// See that the image may still be tried, and remove what a start cut
    /// short was writing. One that failed three times is removed itself.
    ///
    /// # Errors
    /// It failed three times.
    pub(crate) fn left(&self) -> anyhow::Result<()> {
        Self::remove(&self.paths.half_made());
        let left = self.count().left();
        if left.is_err() {
            Self::remove(&self.paths.arrived());
        }
        left
    }

    /// Count a try before it writes anything, so one cut short counts too.
    ///
    /// # Errors
    /// The volume cannot be written.
    pub(crate) fn begin(&self) -> anyhow::Result<()> {
        std::fs::write(self.paths.tries(), self.count().next()).context("counting the tries")
    }

    /// The disk is made: forget the tries.
    pub(crate) fn done(&self) {
        let _ = std::fs::remove_file(self.paths.tries());
    }

    fn remove(files: &[String]) {
        for file in files {
            let _ = std::fs::remove_file(file);
        }
    }

    fn count(&self) -> Count {
        Count::read(std::fs::read_to_string(self.paths.tries()).ok().as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::Tries;
    use losos_machine_core::Paths;
    use std::path::Path;

    #[test]
    fn an_image_gets_three_tries_and_a_made_disk_forgets_them() {
        let folder = std::env::temp_dir().join(format!("losos-tries-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let paths = Paths::on(&folder.display().to_string());
        let tries = Tries { paths: &paths };
        std::fs::write(paths.fetched(), "broken").expect("a download");
        for _ in 0..3 {
            std::fs::write(paths.draft(), "half").expect("a draft");
            tries.left().expect("still tried");
            assert!(!Path::new(&paths.draft()).exists() && Path::new(&paths.fetched()).exists());
            tries.begin().expect("counted");
        }
        let why = tries.left().expect_err("given up").to_string();
        assert!(why.contains("in 3 tries"), "{why}");
        assert!(!Path::new(&paths.fetched()).exists());

        tries.done();
        assert!(tries.left().is_ok());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
