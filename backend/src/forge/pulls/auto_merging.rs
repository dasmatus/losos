//! Pull requests that merge by themselves once nothing is in the way
//! ([`Readiness`] says when). They merge as the person who turned it on.

use super::{Asked, Merging, Pulls};
use crate::forge::api::Answer;
use crate::forge::db::{AutoMerge, Issue, Permission, User};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use crate::forge::statuses;
use actix_web::{web, HttpRequest};
use losos_forge_core::pulls::{
    Fit, MergeAsk, MergeStyle, Readiness, Refusal, Rights, Standing, Verdicts, Wait,
};
use serde_json::{json, Value};

/// Turning it on and off.
pub(super) struct AutoMerging;

impl AutoMerging {
    pub(super) async fn start(
        req: HttpRequest,
        path: web::Path<(String, String, i64)>,
        body: web::Json<MergeAsk>,
        state: web::Data<State>,
    ) -> Answer {
        let asked = Asked::find(&req, &state, (&path.0, &path.1, path.2), true)?;
        let user = asked.merger()?;
        let style = body.check(asked.pull())?;
        let ends = asked.pulls().ends(asked.pull())?;
        let head = ends.head().as_deref().ok_or_else(Refusal::head_gone)?;
        body.saw(head)?;
        let how = (style.as_str(), body.delete_branch());
        asked
            .pulls()
            .start_auto_merge(asked.pull(), head, user, how)?;
        let (repo, pull) = (asked.repo().clone(), asked.pull().clone());
        web::block({
            let state = state.clone();
            move || Pulls::new(&state, &repo).try_auto_merge(&pull)
        })
        .await
        .map_err(|error| Fail::from(anyhow::anyhow!("{error}")))?;
        asked.shown(&asked.again()?)
    }

    pub(super) fn stop(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let user = asked.person()?;
        let store = state.store();
        if let Some(auto) = store.auto_merge(asked.pull().id())? {
            if auto.user_id() != user.id() && asked.permission() < Permission::Write {
                return Err(Rights::cannot_merge().into());
            }
            store.stop_auto_merge(asked.pull().id())?;
        }
        asked.shown(&asked.again()?)
    }
}

impl Pulls<'_> {
    fn start_auto_merge(
        &self,
        pull: &Issue,
        head: &str,
        user: &User,
        how: (&str, bool),
    ) -> anyhow::Result<()> {
        let store = self.state().store();
        store.start_auto_merge((pull, head), user, how)?;
        for commit in self.commits(pull)? {
            if !statuses::list(store, self.repo().id(), commit.sha())?.is_empty() {
                return store.expect_checks(pull.id());
            }
        }
        Ok(())
    }

    /// Someone pushed to its head: `None` is the box itself. Commits of
    /// someone who may not merge are not merged unseen.
    pub(super) fn head_moved(&self, pull: &Issue, pusher: Option<&User>) -> anyhow::Result<()> {
        let trusted = match pusher {
            Some(user) => self.permission(user)? >= Permission::Write,
            None => true,
        };
        let store = self.state().store();
        match self.ends(pull)?.head() {
            Some(head) if trusted => store.vouch_auto_merge(pull.id(), head),
            _ => store.stop_auto_merge(pull.id()),
        }
    }

    /// Merge `pull` if someone has turned that on and nothing is in the way.
    /// A failure is a line in the log, and the next event tries again.
    pub(super) fn try_auto_merge(&self, pull: &Issue) {
        match self.merge_if_ready(pull.id()) {
            Ok(Some((pull, user))) => self.merged(&pull, &user),
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(error = ?error, number = pull.number(), "could not merge a pull request by itself");
            }
        }
    }

    fn merge_if_ready(&self, id: i64) -> Result<Option<(Issue, User)>, Fail> {
        let store = self.state().store();
        let _turn = store.merging();
        let (Some(auto), Some(pull)) = (store.auto_merge(id)?, store.issue_by_id(id)?) else {
            return Ok(None);
        };
        let user = store.user_by_id(auto.user_id())?;
        let still_may = match &user {
            Some(user) => self.permission(user)? >= Permission::Write,
            None => false,
        };
        let Some(user) = user.filter(|_| still_may && !pull.closed()) else {
            store.stop_auto_merge(id)?;
            return Ok(None);
        };
        let standing = self.standing(&pull)?;
        let moved = standing.ends().head().as_deref() != Some(auto.head_sha());
        if moved || self.waits_for(&pull, &auto, &standing)?.is_some() {
            return Ok(None);
        }
        Merging::new(self.state(), self.repo(), &pull, &user, &auto.ask()).run()?;
        Ok(store.issue_by_id(id)?.map(|pull| (pull, user)))
    }

    fn waits_for(
        &self,
        pull: &Issue,
        auto: &AutoMerge,
        standing: &Standing,
    ) -> anyhow::Result<Option<Wait>> {
        let store = self.state().store();
        let checks: Vec<_> = statuses::list(store, self.repo().id(), auto.head_sha())?
            .iter()
            .map(|check| *check.state())
            .collect();
        if !checks.is_empty() && !auto.had_checks() {
            store.expect_checks(pull.id())?;
        }
        Ok(Readiness::build()
            .stage(*pull.stage())
            .fit(Fit::of(
                standing.mergeable().unwrap_or(false),
                standing.fast_forward(),
            ))
            .style(MergeStyle::parse(auto.style()).unwrap_or(MergeStyle::Merge))
            .changes_wanted(Verdicts::latest(&store.reviews(pull.id())?).want_changes())
            .checks_due(auto.had_checks())
            .checks(&checks)
            .done()
            .waits_for())
    }

    /// `pull` merged as `user`: say so, and look at those its base moved for.
    pub(super) fn merged(&self, pull: &Issue, user: &User) {
        self.notify("merged", pull, user.login());
        if let Err(error) = self.base_moved(pull, user) {
            tracing::warn!(error = ?error, "could not look at the pull requests after a merge");
        }
    }

    fn base_moved(&self, merged: &Issue, user: &User) -> anyhow::Result<()> {
        self.state().store().stop_auto_merge(merged.id())?;
        let base = merged.base_branch();
        for pull in self.open()? {
            let on_top = pull.head_branch() == base;
            if on_top {
                self.head_moved(&pull, Some(user))?;
            }
            if on_top || pull.base_branch() == base {
                self.try_auto_merge(&pull);
            }
        }
        Ok(())
    }

    /// Who turned it on, how it merges and what it waits for, or null.
    pub(super) fn auto_merge_json(
        &self,
        pull: &Issue,
        standing: &Standing,
    ) -> anyhow::Result<Value> {
        let store = self.state().store();
        let Some(auto) = store.auto_merge(pull.id())?.filter(|_| !pull.closed()) else {
            return Ok(Value::Null);
        };
        let user = store.user_by_id(auto.user_id())?;
        Ok(json!({
            "user": { "login": user.map_or_default(|user| user.login().clone()) },
            "style": auto.style(),
            "delete_branch": auto.delete_branch(),
            "since": auto.created(),
            "waits_for": self.waits_for(pull, &auto, standing)?,
        }))
    }
}
