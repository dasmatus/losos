//! Merging a pull request: the checks, the new commit and the branches.

use super::{Asked, Pulls};
use crate::forge::api::Answer;
use crate::forge::db::{Issue, Repo, User};
use crate::forge::fail::Fail;
use crate::forge::gitcmd::Signature;
use crate::forge::server::State;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::pulls::{Branches, History, MergeAsk, MergeMessage, MergeStyle, Refusal};
use serde_json::json;

/// One merge and everything it needs, run off the request thread.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Merging<'a> {
    state: &'a State,
    repo: &'a Repo,
    pull: &'a Issue,
    user: &'a User,
    ask: &'a MergeAsk,
}

impl Merging<'_> {
    pub(super) async fn answer(
        req: HttpRequest,
        path: web::Path<(String, String, i64)>,
        body: web::Json<MergeAsk>,
        state: web::Data<State>,
    ) -> Answer {
        let asked = Asked::find(&req, &state, (&path.0, &path.1, path.2), true)?;
        let user = asked.merger()?;
        body.check(asked.pull())?;
        let merged = web::block({
            let (repo, id, user) = (asked.repo().clone(), asked.pull().id(), user.clone());
            let state = state.clone();
            move || Self::now(&state, (&repo, id), &user, &body)
        })
        .await
        .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))??;
        let pull = asked.again()?;
        let mut doc = asked
            .pulls()
            .json(&pull, asked.permission(), asked.caller())?;
        doc["sha"] = json!(merged);
        Ok(HttpResponse::Ok().json(doc))
    }

    fn pulls(&self) -> Pulls<'_> {
        Pulls::new(self.state, self.repo)
    }

    /// Pull request `id` as it is once it is its turn, merged as `user`
    /// asked. Returns the base's new commit.
    fn now(
        state: &State,
        (repo, id): (&Repo, i64),
        user: &User,
        ask: &MergeAsk,
    ) -> Result<String, Fail> {
        let store = state.store();
        let gone = || Fail::not_found("pull request");
        let turn = store.merging();
        let pull = store.issue_by_id(id)?.ok_or_else(gone)?;
        let merged = Merging::new(state, repo, &pull, user, ask).run()?;
        drop(turn);
        let pull = store.issue_by_id(id)?.ok_or_else(gone)?;
        Pulls::new(state, repo).merged(&pull, user);
        Ok(merged)
    }

    /// The merge itself, by whoever has the turn to. Returns the base's new
    /// commit.
    pub(super) fn run(&self) -> Result<String, Fail> {
        let style = self.ask.check(self.pull)?;
        let (git, store, dir) = (self.state.git(), self.state.store(), self.pulls().dir());
        let branches = Branches::of(self.pull)?;
        let head = git
            .commit_of(&dir, branches.head())?
            .ok_or_else(Refusal::head_gone)?;
        let base = git
            .commit_of(&dir, branches.base())?
            .ok_or_else(|| branches.base_gone())?;
        self.ask.saw(&head)?;
        let merged = |commit: &str| {
            store.mark_merged(self.pull.id(), commit, &head, &base, Some(self.user.id()))
        };
        if git.is_ancestor(&dir, &head, &base)? {
            merged(&base)?;
            return Ok(base);
        }
        let new = self.new_commit(style, (&base, &head), branches)?;
        git.move_branch(&dir, branches.base(), &new, &base)
            .map_err(|_| branches.base_moved())?;
        merged(&new)?;
        store.touch_repo(self.repo.id())?;
        if self.ask.drops(branches.head(), self.repo.default_branch()) {
            if let Err(error) = git.delete_branch(&dir, branches.head(), &head) {
                tracing::warn!(error = ?error, "could not delete the merged branch");
            }
        }
        tracing::info!(
            repo = format!("{}/{}", self.repo.owner(), self.repo.name()),
            number = self.pull.number(),
            style = style.as_str(),
            by = self.user.login().as_str(),
            "merged"
        );
        Ok(new)
    }

    /// The commit the base moves to, as the style says.
    fn new_commit(
        &self,
        style: MergeStyle,
        (base, head): (&str, &str),
        branches: Branches<'_>,
    ) -> Result<String, Fail> {
        let (git, dir) = (self.state.git(), self.pulls().dir());
        if style == MergeStyle::FastForward {
            if !git.is_ancestor(&dir, base, head)? {
                return Err(branches.cannot_fast_forward().into());
            }
            return Ok(head.to_string());
        }
        let merge = git.merge_tree(&dir, base, head)?;
        branches.agree(merge.conflicts())?;
        let message = MergeMessage::new(self.pull, self.ask.message().as_deref());
        let who = Signature::of(self.user);
        let commit = if style == MergeStyle::Squash {
            let commits = if message.asked().is_none() {
                git.log(&dir, Some(base), head, History::longest())
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let text = message.squash(&commits);
            git.commit_tree(&dir, merge.tree(), &[base], &text, &who)?
        } else {
            let text = message.merge(branches.head());
            git.commit_tree(&dir, merge.tree(), &[base, head], &text, &who)?
        };
        Ok(commit)
    }
}
