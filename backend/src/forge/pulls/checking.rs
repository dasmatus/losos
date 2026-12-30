//! What a check says about a commit, and the pull requests that waited for
//! it.

use super::Pulls;
use crate::forge::server::State;
use crate::forge::statuses::{self, NewStatus};

impl State {
    /// Writes what a check said about commit `sha`, and merges what waited
    /// for it to pass.
    pub(crate) fn report_status(
        &self,
        repo_id: i64,
        sha: &str,
        status: &NewStatus,
        creator: &str,
    ) -> anyhow::Result<()> {
        statuses::set(self.store(), repo_id, sha, status, creator)?;
        match self.store().repo_by_id(repo_id) {
            Ok(Some(repo)) => Pulls::new(self, &repo).checked(sha),
            Ok(None) => {}
            Err(error) => tracing::warn!(error = ?error, "could not read a repository"),
        }
        Ok(())
    }
}

impl Pulls<'_> {
    /// Look at the pull requests whose head is `sha`, which a check has just
    /// spoken of.
    fn checked(&self, sha: &str) {
        let store = self.state().store();
        let open = match self.open() {
            Ok(open) => open,
            Err(error) => {
                tracing::warn!(error = ?error, "could not read the open pull requests");
                return;
            }
        };
        for pull in open {
            let auto = store.auto_merge(pull.id()).ok().flatten();
            if auto.is_some_and(|auto| auto.head_sha().eq_ignore_ascii_case(sha)) {
                self.try_auto_merge(&pull);
            }
        }
    }
}
