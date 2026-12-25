//! A page of runs: the newest ones someone may see, out of all there are.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

/// The page asked for: of one repository or of all, older than a run.
#[derive(Debug, Default, Deserialize)]
pub struct RunsAsked {
    #[serde(default)]
    owner: String,
    #[serde(default)]
    repo: String,
    #[serde(default)]
    before: Option<i64>,
    #[serde(default)]
    limit: Option<u32>,
}

impl RunsAsked {
    /// The one repository it is about, if it names one.
    #[must_use]
    pub fn repository(&self) -> Option<(&str, &str)> {
        (!self.owner.is_empty() && !self.repo.is_empty())
            .then_some((self.owner.as_str(), self.repo.as_str()))
    }

    /// The page to fill: 30 runs unless it says, and never over 100.
    #[must_use]
    pub fn page<Run>(&self) -> RunsPage<Run> {
        RunsPage {
            limit: self.limit.unwrap_or(30).clamp(1, 100),
            before: self.before,
            reads_left: 10,
            readable: BTreeMap::new(),
            kept: Vec::new(),
        }
    }
}

/// A page being filled. Runs the person may not read are dropped, so it can
/// take more than one read of the database, and gives up after ten.
pub struct RunsPage<Run> {
    limit: u32,
    before: Option<i64>,
    reads_left: u8,
    /// Whether the person may read a repository, once asked.
    readable: BTreeMap<(String, String), bool>,
    kept: Vec<Run>,
}

impl<Run> RunsPage<Run> {
    /// The next read of the database: how many runs, and older than which.
    pub fn next_read(&mut self) -> Option<(Option<i64>, u32)> {
        self.reads_left = self.reads_left.checked_sub(1)?;
        Some((self.before, self.limit))
    }

    /// Whether the person may read `owner`/`repo`. `look` asks LosOS Repos,
    /// once for each repository.
    pub fn may_read(&mut self, owner: &str, repo: &str, look: impl FnOnce() -> bool) -> bool {
        let repository = (owner.to_owned(), repo.to_owned());
        *self.readable.entry(repository).or_insert_with(look)
    }

    pub fn keep(&mut self, run: Run) {
        self.kept.push(run);
    }

    /// A read is through; `last` is the id of its last run, if it had any.
    /// The page is done once it is full or the runs run out.
    pub fn after(&mut self, last: Option<i64>) {
        match last {
            Some(id) if !self.full() => self.before = Some(id),
            _ => self.reads_left = 0,
        }
    }

    fn most(&self) -> usize {
        usize::try_from(self.limit).unwrap_or(usize::MAX)
    }

    fn full(&self) -> bool {
        self.kept.len() >= self.most()
    }

    #[must_use]
    pub fn runs(mut self) -> Vec<Run> {
        self.kept.truncate(self.most());
        self.kept
    }
}

#[cfg(test)]
mod tests;
