//! The list of a repository's pull requests, how many there are, and the
//! stack one is in. However many there are, the list is one call to git and
//! a fixed number of queries.

use super::{Asked, Pulls, Routing};
use crate::forge::api::{self, need_scope, Answer};
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, IssueFilter};
use crate::forge::fail::Fail;
use crate::forge::gitcmd::Ref;
use crate::forge::server::State;
use actix_web::{web, HttpRequest, HttpResponse, Scope};
use losos_forge_core::issues::{IssueQuery, IssueViews};
use losos_forge_core::pulls::{CheckTally, PullOverview, Stacks, Verdicts};
use serde_json::{json, Value};
use std::collections::HashMap;

pub(super) struct Listing;

impl Listing {
    pub(super) fn routes(scope: Scope) -> Scope {
        scope
            .route(
                "/repos/{owner}/{repo}/pulls",
                web::get().to(Routing::search(Self::list)),
            )
            .route(
                "/repos/{owner}/{repo}/pulls/counts",
                web::get().to(Routing::read(Self::counts)),
            )
            .route(
                "/repos/{owner}/{repo}/pulls/{number}/stack",
                web::get().to(Routing::read(Self::stack)),
            )
    }

    fn list(
        req: &HttpRequest,
        path: &(String, String),
        query: &IssueQuery,
        state: &State,
    ) -> Answer {
        let (caller, repo, _) = Asked::repository(req, state, "issue", false, (&path.0, &path.1))?;
        let filter = query.filter(Some(true))?;
        let list = Pulls::new(state, &repo).listed(filter, &caller)?;
        Ok(HttpResponse::Ok().json(list))
    }

    fn counts(req: &HttpRequest, path: &(String, String), state: &State) -> Answer {
        let (_, repo, _) = Asked::repository(req, state, "issue", false, (&path.0, &path.1))?;
        let (open, closed) = state.store().pull_counts(repo.id())?;
        Ok(HttpResponse::Ok().json(json!({ "open": open, "closed": closed })))
    }

    /// The stack one is in, from the lowest up; empty for one in none.
    fn stack(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), false)?;
        let open = IssueFilter::new(Some(false), Some(true));
        let pulls = state.store().issues(asked.repo().id(), open)?;
        let stacks = Stacks::of(&pulls);
        let line = stacks.line(path.2);
        let shown = line.iter().filter_map(|number| {
            let pull = pulls.iter().find(|pull| pull.number() == *number)?;
            let place = stacks.place(*number)?;
            Some(json!({ "number": number, "title": pull.title(), "place": place.place() }))
        });
        Ok(HttpResponse::Ok().json(shown.collect::<Vec<Value>>()))
    }
}

impl Pulls<'_> {
    fn listed(&self, filter: IssueFilter, caller: &Caller) -> Result<Vec<Value>, Fail> {
        let (store, repo) = (self.state().store(), self.repo());
        let pulls = store.issues(repo.id(), filter)?;
        let stacks = Stacks::of(&pulls);
        let checks = self.tallies(&pulls, caller)?;
        let comments = store.comment_counts(repo.id(), filter)?;
        let reviews = store.reviews_listed(repo.id(), filter)?;
        let requests = store.review_requests_listed(repo.id(), filter)?;
        // Issues are for people who are signed in.
        let linked = match caller.need_person() {
            Ok(_) => Some(store.linked_issue_counts(repo.id())?),
            Err(_) => None,
        };
        let base = api::base(self.state());
        let shown = pulls.iter().map(|pull| {
            let requested = requests.get(&pull.id()).map_or(&[][..], Vec::as_slice);
            let latest = Verdicts::latest(reviews.get(&pull.id()).map_or(&[][..], Vec::as_slice));
            let count = |counts: &HashMap<i64, i64>, of| counts.get(&of).copied().unwrap_or(0);
            let overview = PullOverview::build()
                .checks(checks.get(&pull.id()).copied())
                .comments(count(&comments, pull.id()))
                .review(latest.standing(requested))
                .linked_issues(linked.as_ref().map(|linked| count(linked, pull.number())))
                .stack(stacks.place(pull.number()))
                .done();
            let mut doc = IssueViews::issue(&base, repo, pull, &[]);
            doc["overview"] = overview.json();
            doc
        });
        Ok(shown.collect())
    }

    /// The counted checks on each one's head commit, by its id: where the
    /// branch is now for an open one, where it was for one that ended. None
    /// for a token that may not read the repository's checks.
    fn tallies(
        &self,
        pulls: &[Issue],
        caller: &Caller,
    ) -> anyhow::Result<HashMap<i64, CheckTally>> {
        if pulls.is_empty() || need_scope(caller, "repository", false).is_err() {
            return Ok(HashMap::new());
        }
        let state = self.state();
        let refs: HashMap<String, String> = state
            .git()
            .refs(&self.dir())?
            .iter()
            .map(|at| (at.name().clone(), at.sha().clone()))
            .collect();
        let heads: Vec<(i64, &str)> = pulls
            .iter()
            .filter_map(|pull| {
                let head = if pull.closed() {
                    pull.head_sha().as_ref()
                } else {
                    refs.get(&Ref::head(pull.head_branch().as_deref()?))
                };
                Some((pull.id(), head?.as_str()))
            })
            .collect();
        let commits: Vec<&str> = heads.iter().map(|(_, commit)| *commit).collect();
        let tallies = state.store().check_tallies(self.repo().id(), &commits)?;
        Ok(heads
            .into_iter()
            .filter_map(|(id, commit)| Some((id, *tallies.get(commit)?)))
            .collect())
    }
}

#[cfg(test)]
mod tests;
