//! The clone itself: what the plan asked for, git's arguments, the retries.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::time::Duration;

/// The plan's `git clone [--branch B] URL WORK`, read back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(branch))]
pub struct CloneJob<'argv> {
    /// Where from.
    url: &'argv str,
    /// The directory it goes to.
    work: &'argv str,
    /// The branch, or `None` for the remote's default one.
    branch: Option<&'argv str>,
}

impl<'argv> CloneJob<'argv> {
    /// Read the plan's command line.
    ///
    /// # Errors
    /// The command names no URL and directory.
    pub fn parse(argv: &'argv [String]) -> Result<Self, String> {
        let [.., url, work] = argv else {
            return Err(format!(
                "the clone has no URL and directory: {}",
                argv.join(" ")
            ));
        };
        let branch = argv
            .iter()
            .position(|word| word == "--branch")
            .and_then(|at| argv.get(at + 1))
            .map(String::as_str);
        Ok(Self { url, work, branch })
    }

    /// The arguments git gets: a shallow clone that shows its progress.
    #[must_use]
    pub fn args(&self) -> Vec<&'argv str> {
        let mut args = Vec::from(["clone", "--progress", "--depth", "1"]);
        if let Some(branch) = self.branch {
            args.extend(["--branch", branch]);
        }
        args.extend([self.url, self.work]);
        args
    }

    /// What to say and how long to wait before trying again after attempt
    /// `attempt` (from 1) failed with `cause`. `None` after the last one.
    #[must_use]
    pub fn retry(attempt: u32, cause: &str) -> Option<(String, Duration)> {
        let attempts = 3;
        (attempt < attempts).then(|| {
            (
                format!(
                    "losos-install: clone attempt {attempt} of {attempts} failed, retrying: {cause}"
                ),
                Duration::from_secs(5 * u64::from(attempt)),
            )
        })
    }
}

#[cfg(test)]
mod tests;
