//! The commit the changes of a pull request are counted from.

use super::Work;
use losos_forge_core::github::Pull;

impl Work<'_> {
    /// A pull request and that commit. One from a fork gets a branch here
    /// while it is open, at `kept`, the ref its commits came with.
    pub(super) fn based(&self, pull: Pull, kept: &str) -> anyhow::Result<(Pull, String)> {
        let (git, dir) = (self.state.git(), self.dir());
        let head_is_here = git.commit_of(&dir, pull.head())?.is_some();
        if pull.is_open() {
            if pull.is_from_a_fork() && head_is_here {
                git.branch_at(&dir, &pull.branch(), kept)?;
            }
            let base = pull.base().to_owned();
            return Ok((pull, base));
        }
        // The site may have dropped the commit the base was at, or not say
        // which it was. What the merge stands on is next best, then where
        // the branches parted, then the head itself: no changes.
        let mut base = git.commit_of(&dir, pull.base())?;
        if let (None, Some(merge)) = (&base, pull.merge_commit()) {
            base = git.parent_of(&dir, merge)?;
        }
        if base.is_none() && head_is_here {
            if let Some(target) = git.commit_of(&dir, pull.base_branch())? {
                base = git.merge_base(&dir, &target, pull.head())?;
            }
        }
        let base = base.unwrap_or_else(|| pull.head().to_owned());
        Ok((pull, base))
    }
}
