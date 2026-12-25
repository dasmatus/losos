//! The routes behind LosOS Repos's GraphQL API (`super::graph`), for the pages,
//! the terminal client and lososd. No listener answers them itself.
//!
//! The shapes follow GitHub's where LosOS used them (`login`, `full_name`,
//! `default_branch`, `private`), so a person who scripted another host
//! recognises them; they are LosOS's own otherwise. Errors are `{"message": "..."}`
//! with the status saying which kind.
//!
//! The administrator's routes under `/api/v1/admin/` are what lososd calls
//! with the admin token: they make sure an account or a repository exists
//! (`PUT`, idempotent), and mint a token for one of the owner's computers
//! after lososd checked the owner's password itself.

use super::auth::Caller;
use super::chat_room::ChatRoom;
use super::db::{Exists, Issue, Permission, Repo, User, Visibility};
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::accounts::{AccountViews, NewToken};
use losos_forge_core::issues::{Attached, IssueQuery, IssueViews};
use losos_forge_core::repos::{
    Checks, CollaboratorAsk, EditRepo, EnsureRepo, FirstCommit, Managing, NewRepo, Origin,
    RepoSearch, RepoView, Repos,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// What the version route says — the tag the tree is (backend/build.rs
/// generates `losos::version::VERSION` from nix/version.nix, so it matches
/// boot menus and os-release), falling back to Cargo's counter outside a
/// full source checkout.
pub const VERSION: &str = crate::version::VERSION;

pub fn routes(cfg: &mut web::ServiceConfig) {
    let scope = web::scope("/api/v1")
        .route("/user", web::get().to(me))
        .route("/user/repos", web::get().to(my_repos))
        .route("/user/repos", web::post().to(create_my_repo))
        .route("/user/tokens", web::get().to(my_tokens))
        .route("/user/tokens", web::post().to(create_my_token))
        .route("/user/tokens/{id}", web::delete().to(delete_my_token))
        .route("/users/{login}", web::get().to(user))
        .route("/users/{login}/repos", web::get().to(user_repos))
        .route("/repos/search", web::get().to(search_repos))
        .route("/repos/{owner}/{repo}", web::get().to(get_repo))
        .route("/repos/{owner}/{repo}", web::patch().to(edit_repo))
        .route("/repos/{owner}/{repo}", web::delete().to(delete_repo))
        .route(
            "/repos/{owner}/{repo}/collaborators",
            web::get().to(collaborators),
        )
        .route(
            "/repos/{owner}/{repo}/collaborators/{login}",
            web::put().to(put_collaborator),
        )
        .route(
            "/repos/{owner}/{repo}/collaborators/{login}",
            web::delete().to(delete_collaborator),
        )
        .route("/repos/{owner}/{repo}/issues", web::get().to(list_issues))
        .route("/repos/{owner}/{repo}/pulls", web::get().to(list_pulls))
        .route(
            "/repos/{owner}/{repo}/issues/{number}",
            web::get().to(get_issue),
        )
        .route(
            "/repos/{owner}/{repo}/issues/{number}/comments",
            web::get().to(issue_comments),
        )
        .route("/repos/{owner}/{repo}/labels", web::get().to(repo_labels))
        .route(
            "/repos/{owner}/{repo}/commits/{sha}/statuses",
            web::get().to(commit_statuses),
        )
        .route(
            "/repos/{owner}/{repo}/statuses/{sha}",
            web::post().to(create_status),
        )
        .route("/admin/users", web::get().to(admin_users))
        .route("/admin/users/{login}", web::put().to(admin_ensure_user))
        .route(
            "/admin/users/{login}/repos/{repo}",
            web::put().to(admin_ensure_repo),
        )
        .route(
            "/admin/users/{login}/tokens",
            web::post().to(admin_create_token),
        )
        .route(
            "/admin/users/{login}/tokens/{name}",
            web::delete().to(admin_delete_token),
        );
    // Pull requests and review, the code, the worktrees: one scope, as a
    // scope that matches the prefix answers 404 for the rest.
    let scope = super::pulls::routes(scope);
    let scope = super::code::routes(scope);
    let scope = super::wiki::routes(scope);
    let scope = super::reviewer::api::routes(scope);
    let scope = super::tracker::api::routes(scope);
    cfg.service(super::worktrees::routes(scope));
}

// ── Answers ─────────────────────────────────────────────────────────────────

pub(super) type Answer = Result<HttpResponse, Fail>;

pub(super) fn need_person(c: &Caller) -> Result<&User, Fail> {
    Ok(c.need_person()?)
}

pub(super) fn need_admin(c: &Caller) -> Result<(), Fail> {
    Ok(c.need_admin()?)
}

pub(super) fn need_scope(c: &Caller, family: &str, write: bool) -> Result<(), Fail> {
    Ok(c.need_scope(family, write)?)
}

pub(super) fn seen_by_nobody(state: &State, c: &Caller) -> Result<(), Fail> {
    Ok(c.may_look(state.config.require_sign_in)?)
}

// ── Views ───────────────────────────────────────────────────────────────────

/// The address a clone uses, as the caller reached the box.
pub(super) fn clone_url(req: &HttpRequest, state: &State, repo: &Repo) -> String {
    let info = req.connection_info();
    Origin::new(info.scheme(), info.host(), &base(state)).clone_url(repo)
}

pub fn repo_json(req: &HttpRequest, state: &State, repo: &Repo, permission: Permission) -> Value {
    let dir = state.config.repo_path(&repo.owner, &repo.name);
    let empty = state.git.refs(&dir).map_or(true, |r| r.is_empty());
    let info = req.connection_info();
    let base = base(state);
    let origin = Origin::new(info.scheme(), info.host(), &base);
    RepoView::new(repo, permission, origin)
        .with_empty(empty)
        .with_ai_review(state.store.ai_review(repo.id).unwrap_or(false))
        .with_chat_via(ChatRoom::via(repo, &state.config))
        .json()
}

// ── Making and finding repositories ─────────────────────────────────────────

/// Make a repository under `owner`: the record, then the bare repository,
/// then (with `readme`) a first commit. A failure on disk takes the record
/// back out, so the two never disagree.
pub(crate) fn create_repo(
    state: &State,
    owner: &User,
    name: &str,
    description: &str,
    visibility: Visibility,
    default_branch: &str,
    readme: bool,
) -> anyhow::Result<Repo> {
    losos_forge_core::Names::place(&owner.login, name).map_err(|e| anyhow::anyhow!(e))?;
    losos_forge_core::Names::branch(default_branch).map_err(|e| anyhow::anyhow!(e))?;
    let repo = state.store.create_repo(
        owner.id,
        name,
        description,
        visibility,
        default_branch,
        None,
    )?;
    let dir = state.config.repo_path(&owner.login, name);
    let existed = dir.exists();
    let made = (|| -> anyhow::Result<()> {
        if existed {
            anyhow::bail!("{} is already on disk", dir.display());
        }
        state.git.init_bare(&dir, default_branch)?;
        if readme {
            let text = FirstCommit::readme(name, description);
            let who = FirstCommit::by(owner);
            state
                .git
                .initial_commit(&dir, default_branch, &text, &who)?;
        }
        Ok(())
    })();
    if let Err(e) = made {
        let _ = state.store.delete_repo(repo.id);
        // Never remove a folder this call did not make.
        if !existed {
            let _ = std::fs::remove_dir_all(&dir);
            super::store::Stores::remove(&dir);
        }
        return Err(e);
    }
    tracing::info!(repo = format!("{}/{name}", owner.login), "repository made");
    Ok(repo)
}

/// The repository a route names and what the caller may do there. Nobody
/// learns that a private repository exists: it is "no such repository".
pub(super) fn find_repo(
    state: &State,
    caller: &Caller,
    owner: &str,
    name: &str,
) -> Result<(Repo, Permission), Fail> {
    let name = losos_forge_core::Names::strip_git(name);
    let repo = state
        .store
        .repo(owner, name)?
        .ok_or_else(|| Fail::not_found("repository"))?;
    let p = state.store.permission_of(caller, &repo)?;
    if p == Permission::None {
        return Err(Fail::not_found("repository"));
    }
    Ok((repo, p))
}

pub(super) fn visible(
    state: &State,
    caller: &Caller,
    repos: Vec<Repo>,
) -> anyhow::Result<Vec<(Repo, Permission)>> {
    let mut out = Vec::new();
    for r in repos {
        let p = state.store.permission_of(caller, &r)?;
        if p > Permission::None {
            out.push((r, p));
        }
    }
    Ok(out)
}

// ── Handlers ────────────────────────────────────────────────────────────────

pub(super) async fn version() -> HttpResponse {
    HttpResponse::Ok().json(json!({ "version": VERSION, "server": "LosOS Repos" }))
}

async fn me(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?;
    need_scope(&c, "user", false)?;
    Ok(HttpResponse::Ok().json(AccountViews::user(u, &c)))
}

async fn user(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    let u = state
        .store
        .user(&path)?
        .ok_or_else(|| Fail::not_found("account"))?;
    Ok(HttpResponse::Ok().json(AccountViews::user(&u, &c)))
}

async fn user_repos(req: HttpRequest, path: web::Path<String>, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let u = state
        .store
        .user(&path)?
        .ok_or_else(|| Fail::not_found("account"))?;
    let repos = state.store.repos_of(u.id)?;
    let list: Vec<Value> = visible(&state, &c, repos)?
        .iter()
        .map(|(r, p)| repo_json(&req, &state, r, *p))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn my_repos(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?;
    need_scope(&c, "repository", false)?;
    // Their own, the ones shared with them, and the ones the box shares
    // with everyone on it.
    let own = state.store.repos_of(u.id)?;
    let shared = state.store.repos_shared_with(u.id)?;
    let repos = Repos::of_a_person(own, shared, state.store.all_repos()?);
    let list: Vec<Value> = visible(&state, &c, repos)?
        .iter()
        .map(|(r, p)| repo_json(&req, &state, r, *p))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn create_my_repo(
    req: HttpRequest,
    body: web::Json<NewRepo>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?.clone();
    need_scope(&c, "repository", true)?;
    let visibility = body.visibility(state.config.default_private)?;
    let repo = create_repo(
        &state,
        &u,
        body.name(),
        body.description(),
        visibility,
        body.branch(),
        body.auto_init(),
    )
    .map_err(|e| {
        if e.downcast_ref::<Exists>().is_some() {
            Fail::from(e)
        } else {
            Fail::bad(e.to_string())
        }
    })?;
    Ok(HttpResponse::Created().json(repo_json(&req, &state, &repo, Permission::Admin)))
}

async fn search_repos(
    req: HttpRequest,
    query: web::Query<RepoSearch>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let repos = state.store.all_repos()?;
    let list = query.pick(visible(&state, &c, repos)?);
    let docs: Vec<Value> = list
        .iter()
        .map(|(r, p)| repo_json(&req, &state, r, *p))
        .collect();
    Ok(HttpResponse::Ok().json(json!({ "ok": true, "data": docs })))
}

async fn get_repo(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Ok(HttpResponse::Ok().json(repo_json(&req, &state, &repo, p)))
}

async fn edit_repo(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    body: web::Json<EditRepo>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Managing::Change.by(p)?;
    let new_name = body.new_name(&repo)?;
    let visibility = body.visibility()?;
    let room = body.room(ChatRoom::takes)?;
    let branch = body.branch()?;
    let dir = state.config.repo_path(&repo.owner, &repo.name);
    if let Some(b) = branch {
        EditRepo::has_branch(&state.git.refs(&dir)?, b)?;
    }
    state
        .store
        .update_repo(repo.id, new_name, body.description(), visibility, branch)?;
    if let Some(room) = room {
        state.store.set_chat_room(repo.id, room)?;
    }
    if let Some(b) = branch {
        state.git.set_head(&dir, b)?;
    }
    if let Some(n) = new_name {
        let to = state.config.repo_path(&repo.owner, n);
        // A change of case alone is the same folder.
        if to != dir {
            if let Err(e) = std::fs::rename(&dir, &to) {
                let _ = state
                    .store
                    .update_repo(repo.id, Some(&repo.name), None, None, None);
                return Err(e.into());
            }
            super::store::Stores::rename(&dir, &to);
            // The wiki goes with it.
            let wiki = state.config.wiki_path(&repo.owner, &repo.name);
            if wiki.exists() {
                let to = state.config.wiki_path(&repo.owner, n);
                if let Err(e) = std::fs::rename(&wiki, &to) {
                    tracing::warn!(wiki = %wiki.display(), error = ?e, "the wiki stayed under the old name");
                } else {
                    super::store::Stores::rename(&wiki, &to);
                }
            }
        }
    }
    let repo = state
        .store
        .repo_by_id(repo.id)?
        .ok_or_else(|| Fail::not_found("repository"))?;
    Ok(HttpResponse::Ok().json(repo_json(&req, &state, &repo, p)))
}

async fn delete_repo(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Managing::Delete.by(p)?;
    state.store.delete_repo(repo.id)?;
    let dir = state.config.repo_path(&repo.owner, &repo.name);
    if let Err(e) = std::fs::remove_dir_all(&dir) {
        tracing::warn!(dir = %dir.display(), error = ?e, "the repository's folder stayed");
    }
    super::store::Stores::remove(&dir);
    let wiki = state.config.wiki_path(&repo.owner, &repo.name);
    if wiki.exists() {
        if let Err(e) = std::fs::remove_dir_all(&wiki) {
            tracing::warn!(dir = %wiki.display(), error = ?e, "the wiki's folder stayed");
        }
        super::store::Stores::remove(&wiki);
    }
    tracing::info!(
        repo = format!("{}/{}", repo.owner, repo.name),
        "repository deleted"
    );
    Ok(HttpResponse::NoContent().finish())
}

async fn collaborators(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", false)?;
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    let list: Vec<Value> = state
        .store
        .collaborators(repo.id)?
        .iter()
        .map(|(u, p)| AccountViews::collaborator(u, *p, &c))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn put_collaborator(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    body: Option<web::Json<CollaboratorAsk>>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Managing::AddPeople.by(p)?;
    // A person from another box can be added by their chat address
    // (`@eva:kitchenbox.local`, or the login it makes) before they ever
    // signed in here.
    let who = if let Some(u) = state.store.user(&path.2)? {
        u
    } else {
        let id = CollaboratorAsk::from_another_box(&path.2)?;
        state.store.ensure_remote_user(&id, "")?
    };
    let asked = body.map(web::Json::into_inner).unwrap_or_default();
    let level = asked.level_for(&who, &repo)?;
    state.store.set_collaborator(repo.id, who.id, level)?;
    Ok(HttpResponse::NoContent().finish())
}

async fn delete_collaborator(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    let who = state
        .store
        .user(&path.2)?
        .ok_or_else(|| Fail::not_found("account"))?;
    // Anyone may leave; only administrators may remove someone else.
    let leaving = c.user().is_some_and(|u| u.id == who.id);
    if !leaving {
        Managing::RemovePeople.by(p)?;
    }
    state
        .store
        .set_collaborator(repo.id, who.id, Permission::None)?;
    Ok(HttpResponse::NoContent().finish())
}

// ── Tokens ──────────────────────────────────────────────────────────────────

fn mint(state: &State, user: &User, body: &NewToken) -> Answer {
    let (name, scopes) = body.checked()?;
    if body.replace() {
        state.store.delete_token(user.id, name)?;
    }
    let (token, value) = state.store.create_token(user.id, name, &scopes)?;
    Ok(HttpResponse::Created().json(AccountViews::minted(&token, &value)))
}

async fn my_tokens(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?;
    need_scope(&c, "user", false)?;
    let list: Vec<Value> = state
        .store
        .tokens(u.id)?
        .iter()
        .map(AccountViews::token)
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn create_my_token(
    req: HttpRequest,
    body: web::Json<NewToken>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?.clone();
    c.need_sign_in()?;
    mint(&state, &u, &body)
}

async fn delete_my_token(
    req: HttpRequest,
    path: web::Path<String>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    let u = need_person(&c)?;
    need_scope(&c, "user", true)?;
    if state.store.delete_token(u.id, &path)? {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(Fail::not_found("token"))
    }
}

// ── The administrator's routes ──────────────────────────────────────────────

async fn admin_users(req: HttpRequest, state: web::Data<State>) -> Answer {
    let c = server::caller(&req, &state)?;
    need_admin(&c)?;
    let list: Vec<Value> = state
        .store
        .users()?
        .iter()
        .map(|u| AccountViews::user(u, &c))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

#[derive(Deserialize)]
struct EnsureUser {
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    email: String,
    admin: Option<bool>,
}

async fn admin_ensure_user(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<EnsureUser>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_admin(&c)?;
    let u = state
        .store
        .ensure_user(&path, body.full_name.trim(), body.email.trim())
        .map_err(|e| Fail::bad(e.to_string()))?;
    if let Some(admin) = body.admin {
        state.store.set_admin(u.id, admin)?;
    }
    let u = state
        .store
        .user_by_id(u.id)?
        .ok_or_else(|| Fail::not_found("account"))?;
    Ok(HttpResponse::Ok().json(AccountViews::user(&u, &c)))
}

async fn admin_ensure_repo(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    body: web::Json<EnsureRepo>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_admin(&c)?;
    let owner = state
        .store
        .user(&path.0)?
        .ok_or_else(|| Fail::not_found("account"))?;
    let visibility = body.visibility()?;
    if let Some(repo) = state.store.repo(&owner.login, &path.1)? {
        return Ok(HttpResponse::Ok().json(repo_json(&req, &state, &repo, Permission::Admin)));
    }
    let repo = create_repo(
        &state,
        &owner,
        &path.1,
        body.description(),
        visibility,
        body.branch(),
        false,
    )
    .map_err(|e| Fail::bad(e.to_string()))?;
    Ok(HttpResponse::Created().json(repo_json(&req, &state, &repo, Permission::Admin)))
}

async fn admin_create_token(
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<NewToken>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_admin(&c)?;
    let u = state
        .store
        .user(&path)?
        .ok_or_else(|| Fail::not_found("account"))?;
    mint(&state, &u, &body)
}

async fn admin_delete_token(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_admin(&c)?;
    let u = state
        .store
        .user(&path.0)?
        .ok_or_else(|| Fail::not_found("account"))?;
    if state.store.delete_token(u.id, &path.1)? {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(Fail::not_found("token"))
    }
}

// ── Issues and pull requests ────────────────────────────────────────────────

pub(super) fn base(state: &State) -> String {
    state.config.base_path.trim_end_matches('/').to_string()
}

fn issues_of(
    req: &HttpRequest,
    path: &(String, String),
    query: &IssueQuery,
    state: &State,
    pulls: Option<bool>,
) -> Answer {
    let c = server::caller(req, state)?;
    seen_by_nobody(state, &c)?;
    need_scope(&c, "issue", false)?;
    let (repo, _) = find_repo(state, &c, &path.0, &path.1)?;
    let filter = query.filter(pulls)?;
    let base = base(state);
    let list: Vec<Value> = state
        .store
        .issues(repo.id, filter)?
        .iter()
        .map(|i| IssueViews::issue(&base, &repo, i, &[]))
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn list_issues(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<IssueQuery>,
    state: web::Data<State>,
) -> Answer {
    issues_of(&req, &path, &query, &state, None)
}

async fn list_pulls(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<IssueQuery>,
    state: web::Data<State>,
) -> Answer {
    issues_of(&req, &path, &query, &state, Some(true))
}

fn find_issue(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    name: &str,
    number: i64,
) -> Result<(Repo, Issue), Fail> {
    let c = server::caller(req, state)?;
    seen_by_nobody(state, &c)?;
    need_scope(&c, "issue", false)?;
    let (repo, _) = find_repo(state, &c, owner, name)?;
    let issue = state
        .store
        .issue(repo.id, number)?
        .ok_or_else(|| Fail::not_found("issue"))?;
    Ok((repo, issue))
}

async fn get_issue(
    req: HttpRequest,
    path: web::Path<(String, String, i64)>,
    state: web::Data<State>,
) -> Answer {
    let (repo, issue) = find_issue(&req, &state, &path.0, &path.1, path.2)?;
    let attachments = state.store.attachments(issue.id)?;
    Ok(HttpResponse::Ok().json(IssueViews::issue(
        &base(&state),
        &repo,
        &issue,
        &attachments,
    )))
}

async fn issue_comments(
    req: HttpRequest,
    path: web::Path<(String, String, i64)>,
    state: web::Data<State>,
) -> Answer {
    let (_, issue) = find_issue(&req, &state, &path.0, &path.1, path.2)?;
    let list: Vec<Value> = state
        .store
        .comments(issue.id)?
        .iter()
        .map(IssueViews::comment)
        .collect();
    Ok(HttpResponse::Ok().json(list))
}

async fn repo_labels(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "issue", false)?;
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    Ok(HttpResponse::Ok().json(state.store.labels(repo.id)?))
}

/// A file attached to an issue, to whoever may read the issue.
pub(super) async fn get_attachment(
    req: HttpRequest,
    path: web::Path<String>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "issue", false)?;
    let uuid = path.into_inner();
    if !Attached::is_id(&uuid) {
        return Err(Fail::not_found("attachment"));
    }
    let (attachment, repo_id) = state
        .store
        .attachment(&uuid)?
        .ok_or_else(|| Fail::not_found("attachment"))?;
    let repo = state
        .store
        .repo_by_id(repo_id)?
        .ok_or_else(|| Fail::not_found("attachment"))?;
    // The same answer for a file one may not see as for one that is not there.
    if state.store.permission_of(&c, &repo)? == Permission::None {
        return Err(Fail::not_found("attachment"));
    }
    let bytes = std::fs::read(
        state
            .config
            .state_dir
            .join("attachments")
            .join(&attachment.uuid),
    )
    .map_err(|_| Fail::not_found("attachment"))?;
    Ok(HttpResponse::Ok()
        .content_type("application/octet-stream")
        .insert_header((
            "Content-Disposition",
            Attached::disposition(&attachment.name),
        ))
        .insert_header(("X-Content-Type-Options", "nosniff"))
        .body(bytes))
}

// ── Commit statuses (`super::statuses`) ────────────────────────────────────

/// `GET /api/v1/repos/{owner}/{repo}/commits/{sha}/statuses`: every check
/// on a commit and the state they add up to.
async fn commit_statuses(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    Checks::commit(&path.2)?;
    let list = super::statuses::list(&state.store, repo.id, &path.2)?;
    Ok(HttpResponse::Ok().json(Checks::json(&list)))
}

/// `POST /api/v1/repos/{owner}/{repo}/statuses/{sha}`: a check of one's
/// own on a commit, the body Gitea and GitHub take. Needs push access.
async fn create_status(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    body: web::Json<super::statuses::NewStatus>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Checks::settable(p, &path.2, &body)?;
    super::statuses::set(&state.store, repo.id, &path.2, &body, Checks::creator(&c))?;
    super::events::status(&repo, &path.2, &body.context, body.state, &body.description);
    let list = super::statuses::list(&state.store, repo.id, &path.2)?;
    Ok(HttpResponse::Created().json(Checks::json(&list)))
}
