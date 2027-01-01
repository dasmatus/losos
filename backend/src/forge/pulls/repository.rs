//! What a repository's branches and records say about its pull requests.

use crate::forge::api;
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, Repo};
use crate::forge::gitcmd::{Commit, FileDiff};
use crate::forge::server::State;
use losos_forge_core::issues::IssueViews;
use losos_forge_core::pulls::{Ends, History, PullPage, Standing, Verdicts, Views};
use losos_forge_core::reviewer::queue::Bot;
use serde_json::Value;
use std::path::PathBuf;

/// The pull requests of one repository.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get, edit(state), new)]
pub(super) struct Pulls<'a> {
    state: &'a State,
    repo: &'a Repo,
}

impl Pulls<'_> {
    /// How reviews and comments are shown, with LosOS Reviewer's name.
    pub(super) fn views() -> Views<'static> {
        Views::new(Bot::login(), Bot::name())
    }

    pub(super) fn dir(&self) -> PathBuf {
        self.state
            .config()
            .repo_path(self.repo.owner(), self.repo.name())
    }

    /// The commit `branch` is at, `None` when it is gone.
    pub(super) fn commit(&self, branch: &str) -> anyhow::Result<Option<String>> {
        self.state.git().commit_of(&self.dir(), branch)
    }

    pub(super) fn ends(&self, pull: &Issue) -> anyhow::Result<Ends> {
        if let Some(kept) = Ends::kept(pull) {
            return Ok(kept);
        }
        let at = |branch: Option<&str>| match branch {
            Some(branch) => self.commit(branch),
            None => Ok(None),
        };
        Ok(Ends::new(
            at(pull.head_branch().as_deref())?,
            at(pull.base_branch().as_deref())?,
        ))
    }

    pub(super) fn standing(&self, pull: &Issue) -> anyhow::Result<Standing> {
        let (git, dir) = (self.state.git(), self.dir());
        let ends = self.ends(pull)?;
        let mut standing = Standing::at(ends.clone());
        let Some((head, base)) = ends.both() else {
            return Ok(standing);
        };
        standing.set_merge_base(git.merge_base(&dir, base, head)?);
        let (ahead, behind) = git.ahead_behind(&dir, base, head)?;
        standing.set_ahead(ahead);
        standing.set_behind(behind);
        if !pull.closed() {
            standing.set_fast_forward(git.is_ancestor(&dir, base, head)?);
            let tried = match standing.merge_base() {
                Some(_) => Some(git.merge_tree(&dir, base, head)?),
                None => None,
            };
            standing.settle(tried);
        }
        Ok(standing)
    }

    /// How many files [`Pulls::diff`] would list.
    fn changed_files(&self, standing: &Standing) -> anyhow::Result<usize> {
        let Some((head, base)) = standing.ends().both() else {
            return Ok(0);
        };
        let left = standing.merge_base().as_deref().unwrap_or(base);
        self.state.git().changed_count(&self.dir(), left, head)
    }

    /// The diff a pull request shows: its head against where it left the base.
    pub(super) fn diff(&self, pull: &Issue) -> anyhow::Result<Vec<FileDiff>> {
        let (git, dir) = (self.state.git(), self.dir());
        let ends = self.ends(pull)?;
        let Some((head, base)) = ends.both() else {
            return Ok(Vec::new());
        };
        let left = git.merge_base(&dir, base, head)?;
        git.diff(&dir, left.as_deref().unwrap_or(base), head)
    }

    /// Its commits, oldest first, the order they were written in.
    pub(super) fn commits(&self, pull: &Issue) -> anyhow::Result<Vec<Commit>> {
        let ends = self.ends(pull)?;
        let Some(head) = ends.head() else {
            return Ok(Vec::new());
        };
        self.commits_between(ends.base().as_deref(), head)
    }

    /// The commits of `head` that `base` lacks, oldest first.
    pub(super) fn commits_between(
        &self,
        base: Option<&str>,
        head: &str,
    ) -> anyhow::Result<Vec<Commit>> {
        let git = self.state.git();
        let mut list = git.log(&self.dir(), base, head, History::longest())?;
        list.reverse();
        Ok(list)
    }

    fn reviewers(&self, pull: &Issue) -> anyhow::Result<Value> {
        let store = self.state.store();
        let latest = Verdicts::latest(&store.reviews(pull.id())?);
        let requested = store.review_requests(pull.id())?;
        // A reviewer who answered is still a person or a program.
        let owners = self.code_owners(pull)?;
        let mut list = latest.json(&requested, |login| {
            Ok::<_, anyhow::Error>(store.user(login)?.is_some_and(|user| user.is_bot()))
        })?;
        for reviewer in list.as_array_mut().into_iter().flatten() {
            let owns = owners
                .iter()
                .any(|owner| reviewer["login"] == *owner.login());
            reviewer["code_owner"] = Value::Bool(owns);
        }
        Ok(list)
    }

    /// The pull request as its page reads it, for `reader` with `permission`.
    pub(super) fn json(
        &self,
        pull: &Issue,
        permission: Permission,
        reader: &Caller,
    ) -> anyhow::Result<Value> {
        let store = self.state.store();
        let standing = self.standing(pull)?;
        let changed_files = self.changed_files(&standing)?;
        let auto_merge = self.auto_merge_json(pull, &standing)?;
        let reviewers = self.reviewers(pull)?;
        let worktree = match pull.head_branch().as_deref() {
            Some(branch) => Views::worktree(&store.worktrees(self.repo.id())?, Some(branch)),
            None => Value::Null,
        };
        let page = PullPage::build()
            .pull(pull)
            .standing(standing)
            .reviewers(reviewers)
            .worktree(worktree)
            .auto_merge(auto_merge)
            .closes(self.closes(pull, reader)?)
            .comments(store.comments(pull.id())?.len())
            .review_comments(store.review_comments(pull.id())?.len())
            .changed_files(changed_files)
            .permission(permission)
            .done();
        let base = api::base(self.state);
        Ok(page.json(IssueViews::issue(&base, self.repo, pull, &[])))
    }
}
