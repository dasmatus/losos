//! The file that counts how often a machine's disk was begun ([`Count`]).

use anyhow::Context as _;
use losos_machine_core::{Count, Paths};

/// The count, kept on the machine's volume until its disk is made.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Tries<'a> {
    paths: &'a Paths,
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
mod tests;
