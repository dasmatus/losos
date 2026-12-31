//! One commit: what it changed, and taking a branch back to it.

use super::api::{find_repo, need_person, need_scope, seen_by_nobody, Answer};
use super::code::{dir_of, readable};
use super::db::{Permission, Repo, User};
use super::gitcmd::Signature;
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::commits::{BranchSince, CommitPage, RestoreAsk, Restoring};
use losos_forge_core::git::Commit;
use losos_forge_core::paths::{CommitId, CommitRow, RefName};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
struct FromQuery {
    /// The branch the commit was opened from; the default one when left out.
    #[serde(rename = "ref")]
    branch: Option<String>,
}

/// The commits of one repository.
pub(super) struct Commits<'a> {
    state: &'a State,
    repo: &'a Repo,
    dir: PathBuf,
}

impl<'a> Commits<'a> {
    pub(super) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope
            .route(
                "/repos/{owner}/{repo}/commits/{sha}",
                web::get().to(Commits::shown),
            )
            .route(
                "/repos/{owner}/{repo}/commits/{sha}/restore",
                web::post().to(Commits::restored),
            )
    }

    fn of(state: &'a State, repo: &'a Repo) -> Self {
        let dir = dir_of(state, repo);
        Self { state, repo, dir }
    }

    async fn shown(
        req: HttpRequest,
        path: web::Path<(String, String, String)>,
        query: web::Query<FromQuery>,
        state: web::Data<State>,
    ) -> Answer {
        let repo = readable(&req, &state, &path.0, &path.1)?;
        let page = web::block(move || {
            let branch = query.branch.as_deref().unwrap_or(repo.default_branch());
            Commits::of(&state, &repo).page(&path.2, branch)
        })
        .await
        .map_err(anyhow::Error::from)??;
        Ok(HttpResponse::Ok().json(page.json()))
    }

    async fn restored(
        req: HttpRequest,
        path: web::Path<(String, String, String)>,
        ask: web::Json<RestoreAsk>,
        state: web::Data<State>,
    ) -> Answer {
        let caller = server::caller(&req, &state)?;
        seen_by_nobody(&state, &caller)?;
        need_scope(&caller, "repository", true)?;
        let user = need_person(&caller)?.clone();
        let (repo, permission) = find_repo(&state, &caller, &path.0, &path.1)?;
        let access = state.store().access_of(&caller, &repo)?;
        if permission < Permission::Write || access < Permission::Write {
            return Err(RestoreAsk::not_allowed().into());
        }
        let made = web::block(move || Commits::of(&state, &repo).restore(&path.2, &ask, &user))
            .await
            .map_err(anyhow::Error::from)??;
        Ok(HttpResponse::Created().json(CommitRow::from(&made).json()))
    }

    /// The commit `id` names, whole or the start of it.
    fn named(&self, id: &str) -> Result<Commit, Fail> {
        let git = self.state.git();
        let found = if CommitId::is_start(id) {
            git.commit_starting(&self.dir, id)?
        } else {
            None
        };
        let sha = found.ok_or_else(|| Fail::not_found("commit"))?;
        self.read(&sha)
    }

    fn read(&self, sha: &str) -> Result<Commit, Fail> {
        let mut log = self.state.git().log(&self.dir, None, sha, 1)?;
        log.pop().ok_or_else(|| Fail::not_found("commit"))
    }

    fn head_of(&self, branch: &str) -> Result<Option<String>, Fail> {
        if !RefName::is_askable(branch) {
            return Ok(None);
        }
        let full = format!("refs/heads/{branch}");
        let refs = self.state.git().refs(&self.dir)?;
        let head = refs.iter().find(|at| *at.name() == full);
        Ok(head.map(|at| at.sha().clone()))
    }

    /// `branch` and how far it moved on from `sha`, when it holds it.
    fn since(&self, branch: &str, sha: &str) -> Result<Option<BranchSince>, Fail> {
        let Some(head) = self.head_of(branch)? else {
            return Ok(None);
        };
        let (ahead, behind) = self.state.git().ahead_behind(&self.dir, sha, &head)?;
        Ok((behind == 0).then(|| BranchSince::new(branch.to_string(), head, ahead)))
    }

    fn page(&self, id: &str, branch: &str) -> Result<CommitPage, Fail> {
        let git = self.state.git();
        let commit = self.named(id)?;
        let parents = git.parents_of(&self.dir, commit.sha())?;
        let before = match parents.first() {
            Some(parent) => parent.clone(),
            None => git.empty_tree(&self.dir)?,
        };
        Ok(CommitPage::build()
            .files(git.diff(&self.dir, &before, commit.sha())?)
            .branch(self.since(branch, commit.sha())?)
            .commit(commit)
            .parents(parents)
            .done())
    }

    /// Puts the files of the commit `id` back on the branch asked for, as a
    /// new commit of `user`'s, and tells everyone a push is told to.
    fn restore(&self, id: &str, ask: &RestoreAsk, user: &User) -> Result<Commit, Fail> {
        ask.check()?;
        let git = self.state.git();
        let commit = self.named(id)?;
        let before = git.refs(&self.dir)?;
        let branch = ask.branch().as_str();
        let head = self
            .head_of(branch)?
            .ok_or_else(|| Fail::not_found("branch"))?;
        ask.saw(&head)?;
        let tree = git.tree_of(&self.dir, commit.sha())?;
        let restoring = Restoring::new(branch, &commit);
        restoring.check(
            git.is_ancestor(&self.dir, commit.sha(), &head)?,
            tree == git.tree_of(&self.dir, &head)?,
        )?;
        let who = Signature::of(user);
        let made = git.commit_tree(&self.dir, &tree, &[&head], &restoring.message(), &who)?;
        if git.move_branch(&self.dir, branch, &made, &head).is_err() {
            return Err(ask.moved().into());
        }
        super::transport::pushed(self.state, self.repo, &self.dir, &before, Some(user), b"");
        self.read(&made)
    }
}
