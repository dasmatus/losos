//! What a push does to the open pull requests.

use super::Pulls;
use crate::forge::db::{Issue, IssueFilter, User};
use losos_forge_core::pulls::Pushed;

impl Pulls<'_> {
    pub(super) fn open(&self) -> anyhow::Result<Vec<Issue>> {
        self.state()
            .store()
            .issues(self.repo().id(), IssueFilter::new(Some(false), Some(true)))
    }

    pub(super) fn after_push(&self, changed: &[(String, String, String)], pusher: Option<&User>) {
        let moved = Pushed::new(changed);
        let open = match self.open() {
            Ok(open) => open,
            Err(error) => {
                tracing::warn!(error = ?error, "could not read the open pull requests");
                return;
            }
        };
        for pull in open.iter().filter(|pull| moved.touches(pull)) {
            if let Err(error) = self.pushed_to(moved, pull, pusher) {
                tracing::warn!(error = ?error, number = pull.number(), "could not look at a pull request after a push");
            }
        }
    }

    fn pushed_to(
        &self,
        moved: Pushed<'_>,
        pull: &Issue,
        pusher: Option<&User>,
    ) -> anyhow::Result<()> {
        let ends = self.ends(pull)?;
        if let Some((head, base)) = moved.may_have_merged(pull, &ends) {
            if self.state().git().is_ancestor(&self.dir(), head, base)? {
                self.state()
                    .store()
                    .mark_merged(pull.id(), base, head, base, None)?;
                self.state().store().stop_auto_merge(pull.id())?;
                self.notify("merged", pull, "");
                return Ok(());
            }
        }
        if moved.synchronises(pull) {
            self.ask_owners(pull, None);
            self.notify("synchronize", pull, "");
            self.head_moved(pull, pusher)?;
        }
        self.try_auto_merge(pull);
        Ok(())
    }
}
