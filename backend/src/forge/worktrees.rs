//! Worktrees: which checkout a branch is being worked on in.
//!
//! A repository on the box has no worktrees of its own; they are on the
//! computers that push to it, one per `git worktree add`. A push names the
//! one it came from in its push options, which git sends when the
//! worktree's config asks it to:
//!
//! ```sh
//! git config extensions.worktreeConfig true
//! git config --worktree push.pushOption "worktree=fix-backup"
//! git config --worktree --add push.pushOption "computer=laptop"
//! ```
//!
//! Every push from that checkout then says `worktree=fix-backup` and
//! `computer=laptop`, and the box records, per person, computer and
//! worktree, the branch it pushed and the commit. The pages list a
//! repository's worktrees and mark a pull request whose branch one of them
//! is on. A person may also record or forget one by hand (`PUT`, `DELETE`).

use super::api::{find_repo, need_person, need_scope, seen_by_nobody, Answer};
use super::db::{Permission, Repo, User, Worktree};
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::worktrees::{Checkout, Mark};
use serde_json::Value;

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    scope
        .route("/repos/{owner}/{repo}/worktrees", web::get().to(list))
        .route("/repos/{owner}/{repo}/worktrees", web::put().to(mark))
        .route(
            "/repos/{owner}/{repo}/worktrees/{id}",
            web::delete().to(forget),
        )
}

/// After a push that named its worktree: what it pushed is recorded.
pub fn record_push(state: &State, repo: &Repo, pusher: &User, preamble: &[u8]) {
    let Some(checkout) = Checkout::of_push(preamble) else {
        return;
    };
    let (name, computer, branch, head) = checkout.into_parts();
    if let Err(e) =
        state
            .store()
            .record_worktree(repo.id(), pusher.id(), &computer, &name, &branch, &head)
    {
        tracing::warn!(error = ?e, "could not record the worktree");
    } else {
        tracing::info!(
            repo = format!("{}/{}", repo.owner(), repo.name()),
            worktree = name.as_str(),
            branch = branch.as_str(),
            "worktree"
        );
    }
}

pub fn worktree_json(state: &State, repo: &Repo, w: &Worktree) -> Value {
    let dir = state.config().repo_path(repo.owner(), repo.name());
    let tip = state.git().commit_of(&dir, w.branch()).ok().flatten();
    w.json(tip.as_deref())
}

async fn list(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    let list: Vec<Value> = state
        .store()
        .worktrees(repo.id())?
        .iter()
        .map(|w| worktree_json(&state, &repo, w))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn mark(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    body: web::Json<Mark>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", true)?;
    let user = need_person(&c)?.clone();
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    if state.store().access_of(&c, &repo)? < Permission::Write {
        return Err(Fail::forbidden(
            "Only people who may push can mark a worktree.",
        ));
    }
    let (name, computer) = body.checked().map_err(Fail::bad)?;
    let dir = state.config().repo_path(repo.owner(), repo.name());
    let head = state
        .git()
        .commit_of(&dir, body.branch())?
        .ok_or_else(|| Fail::bad(format!("There is no branch {}.", body.branch())))?;
    state
        .store()
        .record_worktree(repo.id(), user.id(), &computer, &name, body.branch(), &head)?;
    let w = state
        .store()
        .worktrees(repo.id())?
        .into_iter()
        .find(|w| *w.owner() == *user.login() && *w.computer() == computer && *w.name() == name)
        .ok_or_else(|| Fail::not_found("worktree"))?;
    Ok(HttpResponse::Ok().json(worktree_json(&state, &repo, &w)))
}

async fn forget(
    req: HttpRequest,
    path: web::Path<(String, String, i64)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", true)?;
    let user = need_person(&c)?.clone();
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    let w = state
        .store()
        .worktrees(repo.id())?
        .into_iter()
        .find(|w| w.id() == path.2)
        .ok_or_else(|| Fail::not_found("worktree"))?;
    if !w.may_be_forgotten_by(user.login(), p) {
        return Err(Fail::forbidden("Only its owner can forget a worktree."));
    }
    state.store().delete_worktree(repo.id(), w.id())?;
    Ok(HttpResponse::NoContent().finish())
}
