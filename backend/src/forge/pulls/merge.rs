//! Merging a pull request: the checks, the new commit and the branches.

use super::{signature, COMMIT_LIMIT};
use crate::forge::db::{Issue, Repo, User};
use crate::forge::gitcmd::Signature;
use crate::forge::server::{Fail, State};
use std::fmt::Write as _;

/// One merge and everything it needs, run off the request thread.
pub(super) struct Merging<'a> {
    pub(super) state: &'a State,
    pub(super) repo: &'a Repo,
    pub(super) dir: &'a std::path::Path,
    pub(super) pr: &'a Issue,
    pub(super) user: &'a User,
    pub(super) style: &'a str,
    pub(super) message: Option<&'a str>,
    pub(super) seen: Option<&'a str>,
    pub(super) delete_branch: bool,
}

impl Merging<'_> {
    /// The merge itself. Returns the base's new commit.
    pub(super) fn run(&self) -> Result<String, Fail> {
        let (Some(head_branch), Some(base_branch)) = (
            self.pr.head_branch.as_deref(),
            self.pr.base_branch.as_deref(),
        ) else {
            return Err(Fail::bad("The pull request names no branches."));
        };
        let head = self
            .state
            .git
            .commit_of(self.dir, head_branch)?
            .ok_or_else(|| Fail::bad("The branch it came from is gone."))?;
        let base = self
            .state
            .git
            .commit_of(self.dir, base_branch)?
            .ok_or_else(|| Fail::bad(format!("The branch {base_branch} is gone.")))?;
        if self.seen.is_some_and(|s| s != head) {
            return Err(Fail::new(
                actix_web::http::StatusCode::CONFLICT,
                "New commits were pushed. Look at them, then merge.",
            ));
        }
        if self.state.git.is_ancestor(self.dir, &head, &base)? {
            self.state
                .store
                .mark_merged(self.pr.id, &base, &head, &base, Some(self.user.id))?;
            return Ok(base);
        }
        let who = signature(self.user);
        let title = format!("{} (#{})", self.pr.title, self.pr.number);
        let new = self.new_commit((&base, &head), (base_branch, head_branch), &who, &title)?;
        self.state
            .git
            .move_branch(self.dir, base_branch, &new, &base)
            .map_err(|_| {
                Fail::new(
                    actix_web::http::StatusCode::CONFLICT,
                    format!("{base_branch} moved while merging. Try again."),
                )
            })?;
        self.state
            .store
            .mark_merged(self.pr.id, &new, &head, &base, Some(self.user.id))?;
        self.state.store.touch_repo(self.repo.id)?;
        if self.delete_branch && head_branch != self.repo.default_branch {
            if let Err(e) = self.state.git.delete_branch(self.dir, head_branch, &head) {
                tracing::warn!(error = ?e, "could not delete the merged branch");
            }
        }
        tracing::info!(
            repo = format!("{}/{}", self.repo.owner, self.repo.name),
            number = self.pr.number,
            style = self.style,
            by = self.user.login.as_str(),
            "merged"
        );
        Ok(new)
    }

    /// The commit the base moves to, as the style says.
    fn new_commit(
        &self,
        (base, head): (&str, &str),
        (base_branch, head_branch): (&str, &str),
        who: &Signature,
        title: &str,
    ) -> Result<String, Fail> {
        Ok(if self.style == "fast-forward" {
            if !self.state.git.is_ancestor(self.dir, base, head)? {
                return Err(Fail::bad(format!(
                    "{base_branch} has commits {head_branch} lacks, so it cannot fast-forward. Merge or squash instead."
                )));
            }
            head.to_string()
        } else {
            let m = self.state.git.merge_tree(self.dir, base, head)?;
            if !m.conflicts.is_empty() {
                return Err(Fail::new(
                    actix_web::http::StatusCode::CONFLICT,
                    format!(
                        "These files conflict: {}. Merge {base_branch} into {head_branch} and push.",
                        m.conflicts.join(", ")
                    ),
                ));
            }
            if self.style == "squash" {
                let mut text = self.squash_message(base, head, title);
                if text.trim().is_empty() {
                    text = title.to_string();
                }
                self.state
                    .git
                    .commit_tree(self.dir, &m.tree, &[base], &text, who)?
            } else {
                let text = self.message.map_or_else(
                    || {
                        format!(
                            "Merge pull request #{} from {head_branch}\n\n{}",
                            self.pr.number, self.pr.title
                        )
                    },
                    str::to_string,
                );
                self.state
                    .git
                    .commit_tree(self.dir, &m.tree, &[base, head], &text, who)?
            }
        })
    }

    /// The squash commit's message: the one asked for, else the title and
    /// every commit's subject.
    fn squash_message(&self, base: &str, head: &str, title: &str) -> String {
        self.message.map_or_else(
            || {
                let mut t = title.to_string();
                if let Ok(commits) = self.state.git.log(self.dir, Some(base), head, COMMIT_LIMIT) {
                    if !commits.is_empty() {
                        t.push_str("\n\n");
                        for c in commits.iter().rev() {
                            let _ = writeln!(t, "* {}", c.subject);
                        }
                    }
                }
                t
            },
            str::to_string,
        )
    }
}
