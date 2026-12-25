//! What a push does to the open pull requests.

use super::Pulls;
use crate::forge::db::{Issue, IssueFilter};
use losos_forge_core::pulls::Pushed;

impl Pulls<'_> {
    pub(super) fn open(&self) -> anyhow::Result<Vec<Issue>> {
        self.state.store.issues(
            self.repo.id,
            IssueFilter {
                closed: Some(false),
                pulls: Some(true),
            },
        )
    }

    pub(super) fn after_push(&self, changed: &[(String, String, String)]) {
        let pushed = Pushed(changed);
        let open = match self.open() {
            Ok(open) => open,
            Err(error) => {
                tracing::warn!(error = ?error, "could not read the open pull requests");
                return;
            }
        };
        for pull in open.iter().filter(|pull| pushed.touches(pull)) {
            if let Err(error) = self.pushed_to(pushed, pull) {
                tracing::warn!(error = ?error, number = pull.number, "could not look at a pull request after a push");
            }
        }
    }

    fn pushed_to(&self, pushed: Pushed<'_>, pull: &Issue) -> anyhow::Result<()> {
        let ends = self.ends(pull)?;
        if let Some((head, base)) = pushed.may_have_merged(pull, &ends) {
            if self.state.git.is_ancestor(&self.dir(), head, base)? {
                self.state
                    .store
                    .mark_merged(pull.id, base, head, base, None)?;
                self.notify("merged", pull, "");
                return Ok(());
            }
        }
        if pushed.synchronises(pull) {
            self.notify("synchronize", pull, "");
        }
        Ok(())
    }
}
