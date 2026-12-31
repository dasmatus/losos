//! What the pages show of a repository's code: its branches, a folder or a
//! file at a commit, the README, and the history.
//!
//! Every read goes through git (`ls-tree`, `cat-file`, `log`); nothing is
//! checked out. A path from a request is checked by [`RepoPath`] first.

use super::api::{find_repo, need_scope, seen_by_nobody, Answer};
use super::db::Repo;
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::paths::{BranchRow, CommitRow, RefName, RepoPath, TreeRow};
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    super::commits::Commits::routes(scope)
        .route("/repos/{owner}/{repo}/branches", web::get().to(branches))
        .route(
            "/repos/{owner}/{repo}/contents",
            web::get().to(contents_root),
        )
        .route(
            "/repos/{owner}/{repo}/contents/{path:.*}",
            web::get().to(contents),
        )
        .route("/repos/{owner}/{repo}/readme", web::get().to(readme))
        .route("/repos/{owner}/{repo}/commits", web::get().to(commits))
}

pub(super) fn dir_of(state: &State, repo: &Repo) -> PathBuf {
    state.config().repo_path(repo.owner(), repo.name())
}

#[derive(Deserialize)]
struct RefQuery {
    /// A branch or a commit id; the default branch when left out.
    #[serde(rename = "ref")]
    rev: Option<String>,
}

/// The commit a `ref` query names, or `None` for an empty repository.
fn commit_for(state: &State, repo: &Repo, rev: Option<&str>) -> Result<Option<String>, Fail> {
    let rev = rev.unwrap_or(repo.default_branch());
    if !RefName::is_askable(rev) {
        return Err(Fail::not_found("branch"));
    }
    Ok(state.git().commit_of(&dir_of(state, repo), rev)?)
}

pub(super) fn readable(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    name: &str,
) -> Result<Repo, Fail> {
    let c = server::caller(req, state)?;
    seen_by_nobody(state, &c)?;
    need_scope(&c, "repository", false)?;
    let (repo, _) = find_repo(state, &c, owner, name)?;
    Ok(repo)
}

async fn branches(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let repo = readable(&req, &state, &path.0, &path.1)?;
    let dir = dir_of(&state, &repo);
    let mut found = Vec::new();
    for r in state.git().refs(&dir)? {
        if r.name().starts_with("refs/heads/") {
            let last = state.git().log(&dir, None, r.sha(), 1)?.into_iter().next();
            found.push((r, last));
        }
    }
    let rows = found.iter().filter_map(|(r, last)| {
        let name = r.name().strip_prefix("refs/heads/")?;
        Some(
            BranchRow::build()
                .name(name)
                .default(name == *repo.default_branch())
                .sha(r.sha())
                .last(last.as_ref().map(CommitRow::from))
                .done(),
        )
    });
    Ok(HttpResponse::Ok().json(BranchRow::listed(rows.collect())))
}

fn entry_at(state: &State, repo: &Repo, commit: &str, path: &str) -> Result<Value, Fail> {
    let dir = dir_of(state, repo);
    let entries = state.git().ls_tree(&dir, commit, path)?;
    let rows: Vec<TreeRow<'_>> = entries.iter().map(TreeRow::from).collect();
    if !TreeRow::is_file_at(&rows, path) {
        if rows.is_empty() && !path.is_empty() {
            return Err(Fail::not_found("file"));
        }
        return Ok(TreeRow::folder(&rows, Some(commit), path));
    }
    let (bytes, size) = state
        .git()
        .blob(&dir, rows[0].oid(), TreeRow::most_shown())?;
    Ok(rows[0].file(commit, &bytes, size))
}

async fn contents_root(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<RefQuery>,
    state: web::Data<State>,
) -> Answer {
    let repo = readable(&req, &state, &path.0, &path.1)?;
    let Some(commit) = commit_for(&state, &repo, query.rev.as_deref())? else {
        return Ok(HttpResponse::Ok().json(TreeRow::folder(&[], None, "")));
    };
    Ok(HttpResponse::Ok().json(entry_at(&state, &repo, &commit, "")?))
}

async fn contents(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    query: web::Query<RefQuery>,
    state: web::Data<State>,
) -> Answer {
    let repo = readable(&req, &state, &path.0, &path.1)?;
    let file = RepoPath::clean(&path.2).ok_or_else(|| Fail::not_found("file"))?;
    let commit =
        commit_for(&state, &repo, query.rev.as_deref())?.ok_or_else(|| Fail::not_found("file"))?;
    Ok(HttpResponse::Ok().json(entry_at(&state, &repo, &commit, &file)?))
}

/// The README at the top of a commit: the first of the usual names.
async fn readme(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<RefQuery>,
    state: web::Data<State>,
) -> Answer {
    let repo = readable(&req, &state, &path.0, &path.1)?;
    let commit = commit_for(&state, &repo, query.rev.as_deref())?
        .ok_or_else(|| Fail::not_found("README"))?;
    let dir = dir_of(&state, &repo);
    let entries = state.git().ls_tree(&dir, &commit, "")?;
    let pick = entries
        .iter()
        .find(|e| e.kind() == "blob" && RepoPath::is_readme(e.name()))
        .ok_or_else(|| Fail::not_found("README"))?;
    Ok(HttpResponse::Ok().json(entry_at(&state, &repo, &commit, pick.path())?))
}

#[derive(Deserialize)]
struct LogQuery {
    #[serde(rename = "sha")]
    rev: Option<String>,
    limit: Option<usize>,
}

async fn commits(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<LogQuery>,
    state: web::Data<State>,
) -> Answer {
    let repo = readable(&req, &state, &path.0, &path.1)?;
    let Some(commit) = commit_for(&state, &repo, query.rev.as_deref())? else {
        return Ok(HttpResponse::Ok().json(Vec::<Value>::new()));
    };
    let list: Vec<Value> = state
        .git()
        .log(
            &dir_of(&state, &repo),
            None,
            &commit,
            CommitRow::page(query.limit),
        )?
        .iter()
        .map(|c| CommitRow::from(c).json())
        .collect();
    Ok(HttpResponse::Ok().json(list))
}
