//! Git's smart HTTP protocol: clone, fetch and push.
//!
//! Three addresses per repository, all below `/repos/<owner>/<name>.git/` on
//! the box (nginx takes `/git` off before they arrive here):
//!
//!   * `GET  info/refs?service=git-upload-pack|git-receive-pack`, the refs;
//!   * `POST git-upload-pack`, a clone or a fetch;
//!   * `POST git-receive-pack`, a push.
//!
//! git does the work: each request runs `git upload-pack` or `git
//! receive-pack` with `--stateless-rpc`, the request body on its stdin and
//! its stdout streamed back as the answer, as `git http-backend` does.
//! Protocol version 2 passes through in `Git-Protocol`.
//!
//! What this file adds is who may, by the rules of
//! [`losos_forge_core::access`]: reading needs read access, pushing write
//! access, and nobody (no token, no LosOS Login) is asked for credentials
//! with a 401, which is what makes git call its credential helper.

use super::db::{Repo, User};
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use losos_forge_core::access::{Address, Refusal};
use losos_forge_core::wire::{Kept, Protocol, Service};
use losos_forge_core::{paths::RefName, wiki::Site};
use std::path::PathBuf;
use std::sync::PoisonError;
use tokio::io::AsyncReadExt;

mod speedrun;
mod speedrun_pipe;
use speedrun::SpeedrunCalls;
mod rpc;
use rpc::Rpc;

pub fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/{owner}/{repo}/info/refs", web::get().to(info_refs))
        .route(
            "/{owner}/{repo}/git-upload-pack",
            web::post().to(upload_pack),
        )
        .route(
            "/{owner}/{repo}/git-receive-pack",
            web::post().to(receive_pack),
        )
        .configure(SpeedrunCalls::routes);
}

#[derive(serde::Deserialize)]
struct InfoRefsQuery {
    service: Option<String>,
}

/// What [`authorize`] found: the repository, where it is, who is pushing,
/// and the branches they are kept to (`own_branches`), if any.
struct Allowed {
    repo: Repo,
    dir: PathBuf,
    user: Option<User>,
    own_branches: Option<String>,
    /// The repository's wiki (`<name>.wiki.git`) rather than its code.
    wiki: bool,
}

/// The repository `owner`/`repo` names and what the caller may do there,
/// or the answer for a request that may not go on. A push to a repository
/// that does not exist makes it when the box allows push-to-create and it
/// is in the pusher's own namespace.
fn authorize(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    repo: &str,
    service: Service,
    may_create: bool,
) -> Result<Allowed, Fail> {
    let caller = server::caller(req, state)?;
    let Address { owner, name, wiki } =
        Address::parse(owner, repo).ok_or_else(|| Fail::not_found("repository"))?;
    let may_create = may_create && !wiki;
    if caller.is_nobody() && state.config.require_sign_in {
        return Err(Fail::unauthorized("Sign in to use LosOS Repos."));
    }
    let found = state.store.repo(owner, name)?;
    let repo = if let Some(r) = found {
        r
    } else {
        let maker = (may_create && state.config.push_create)
            .then(|| caller.may_make_under(owner))
            .flatten();
        if let Some(user) = maker {
            super::api::create_repo(
                state,
                user,
                name,
                "",
                super::db::Visibility::from_private(state.config.default_private),
                "main",
                false,
            )
            .map_err(|e| Fail::bad(e.to_string()))?
        } else {
            return Err(caller.finds_nothing().into());
        }
    };
    let permission = state.store.permission_of(&caller, &repo)?;
    let access = caller.repo_access(permission);
    // A person from another box pushes to their own branches only, which
    // `rpc` checks before git sees the push.
    let own_branches = match service {
        Service::ReceivePack if access < service.needs() && !wiki => {
            caller.own_branches(permission)
        }
        _ => None,
    };
    if access < service.needs() && own_branches.is_none() {
        return Err(caller.falls_short(access).into());
    }
    if wiki {
        let path = state.config.wiki_path(&repo.owner, &repo.name);
        if !path.join("HEAD").exists() {
            // The first push makes the wiki, as the first page saved in
            // the browser does.
            if service != Service::ReceivePack {
                return Err(Fail::not_found("wiki"));
            }
            state.git.init_bare(&path, Site::first_branch())?;
        }
        return Ok(Allowed {
            repo,
            dir: path,
            user: caller.user().cloned(),
            own_branches: None,
            wiki,
        });
    }
    let path = state.config.repo_path(&repo.owner, &repo.name);
    if !path.join("HEAD").exists() {
        tracing::error!(path = %path.display(), "a repository on record is missing on disk");
        return Err(Fail::not_found("repository"));
    }
    Ok(Allowed {
        repo,
        dir: path,
        user: caller.user().cloned(),
        own_branches,
        wiki,
    })
}

fn internal<E: std::fmt::Debug>(e: E) -> HttpResponse {
    tracing::error!(error = ?e, "LosOS Repos could not answer");
    actix_web::ResponseError::error_response(&Fail::from(Refusal::broken()))
}

fn protocol(req: &HttpRequest) -> Option<String> {
    req.headers()
        .get("git-protocol")
        .and_then(|v| v.to_str().ok())
        .and_then(Protocol::clean)
}

async fn info_refs(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    query: web::Query<InfoRefsQuery>,
    state: web::Data<State>,
) -> HttpResponse {
    let (owner, repo) = path.into_inner();
    // The dumb protocol (no service) is not offered.
    let Some(service) = query.service.as_deref().and_then(Service::parse) else {
        return HttpResponse::Forbidden().json(server::message(
            "LosOS Repos speaks git's smart protocol only. Update git.",
        ));
    };
    let dir = match authorize(&req, &state, &owner, &repo, service, true) {
        Ok(v) => v.dir,
        Err(fail) => return actix_web::ResponseError::error_response(&fail),
    };
    let protocol = protocol(&req);
    let mut cmd = state.git.async_command();
    cmd.arg(service.command())
        .args(["--stateless-rpc", "--advertise-refs"])
        .arg(&dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit());
    if let Some(p) = &protocol {
        cmd.env("GIT_PROTOCOL", p);
    }
    let out = match cmd.output().await {
        Ok(o) if o.status.success() => o.stdout,
        Ok(o) => return internal(format!("git {} exited {}", service.command(), o.status)),
        Err(e) => return internal(e),
    };
    let mut body = service.announced(protocol.as_deref());
    body.extend(out);
    HttpResponse::Ok()
        .content_type(service.advertisement_type())
        .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
        .body(body)
}

async fn upload_pack(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    payload: web::Payload,
    state: web::Data<State>,
) -> HttpResponse {
    rpc(req, path, payload, state, Service::UploadPack).await
}

async fn receive_pack(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    payload: web::Payload,
    state: web::Data<State>,
) -> HttpResponse {
    rpc(req, path, payload, state, Service::ReceivePack).await
}

async fn rpc(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    mut payload: web::Payload,
    state: web::Data<State>,
    service: Service,
) -> HttpResponse {
    let (owner, repo_name) = path.into_inner();
    let Allowed {
        repo,
        dir,
        user: pusher,
        own_branches,
        wiki,
    } = match authorize(&req, &state, &owner, &repo_name, service, false) {
        Ok(v) => v,
        Err(fail) => return actix_web::ResponseError::error_response(&fail),
    };
    if let Some(answer) = Rpc::refuses(&req, service) {
        return answer;
    }
    let gzip = req
        .headers()
        .get("content-encoding")
        .and_then(|v| v.to_str().ok())
        .is_some_and(Protocol::is_gzip);

    let mut whole: Option<Vec<u8>> = None;
    if let Some(prefix) = &own_branches {
        match Rpc::own_branches(&mut payload, gzip, prefix).await {
            Ok(raw) => whole = Some(raw),
            Err(answer) => return *answer,
        }
    }

    // A wiki's push has none of a repository's bookkeeping: no events, no
    // checks, no worktrees.
    let before = if service == Service::ReceivePack && !wiki {
        match state.git.refs(&dir) {
            Ok(r) => Some(r),
            Err(e) => return internal(e),
        }
    } else {
        None
    };

    let mut cmd = state.git.async_command();
    cmd.arg(service.command())
        .arg("--stateless-rpc")
        .arg(&dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .kill_on_drop(true);
    if let Some(p) = protocol(&req) {
        cmd.env("GIT_PROTOCOL", p);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return internal(e),
    };
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return internal("git has no pipes");
    };

    // The start of a push's body, kept for its push options (the worktree
    // it came from, `worktrees.rs`).
    let preamble = std::sync::Arc::new(std::sync::Mutex::new(Kept::default()));
    let keep = (service == Service::ReceivePack).then(|| preamble.clone());

    actix_web::rt::spawn(Rpc::feed(stdin, payload, whole, gzip, keep));

    // No answer before git has one. git reads the whole request before it
    // writes a byte, and nginx stops sending a request body once the
    // upstream has answered: a status line sent early leaves a large push
    // waiting forever for the rest of its pack.
    let mut stdout = stdout;
    let mut first = vec![0u8; 64 * 1024];
    let n = match stdout.read(&mut first).await {
        Ok(n) => n,
        Err(e) => return internal(e),
    };
    first.truncate(n);

    // git's answer out as it is written, then the bookkeeping of a push.
    let state = state.into_inner();
    let after_push = (service == Service::ReceivePack).then(|| {
        let state = state.clone();
        let dir = dir.clone();
        move || {
            // Into the speedrun store (wikis too), beside the answer.
            super::store::Stores(&state.config).import_later(&dir);
            if let Some(before) = before {
                let preamble = preamble.lock().unwrap_or_else(PoisonError::into_inner);
                pushed(
                    &state,
                    &repo,
                    &dir,
                    &before,
                    pusher.as_ref(),
                    preamble.bytes(),
                );
            }
        }
    });
    let rest = Answer {
        stdout,
        child: Some(child),
        after: after_push.map(|f| Box::new(f) as Box<dyn FnOnce() + Send>),
    }
    .into_stream();
    let head = futures_util::stream::iter(
        (!first.is_empty()).then(|| Ok::<_, std::io::Error>(web::Bytes::from(first))),
    );
    let body = head.chain(rest);
    HttpResponse::Ok()
        .content_type(service.result_type())
        .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
        .streaming(body)
}

/// git's stdout as a response body, and what to do once git is done.
struct Answer {
    stdout: tokio::process::ChildStdout,
    child: Option<tokio::process::Child>,
    after: Option<Box<dyn FnOnce() + Send>>,
}

impl Answer {
    fn into_stream(self) -> impl futures_util::Stream<Item = Result<web::Bytes, std::io::Error>> {
        futures_util::stream::unfold(Some(self), |answer| async move {
            let mut answer = answer?;
            let mut buf = vec![0u8; 64 * 1024];
            match answer.stdout.read(&mut buf).await {
                Ok(0) => {
                    if let Some(mut child) = answer.child.take() {
                        match child.wait().await {
                            Ok(status) if !status.success() => {
                                tracing::warn!(%status, "git ended with an error");
                            }
                            Err(e) => tracing::warn!(error = ?e, "could not wait for git"),
                            _ => {}
                        }
                    }
                    if let Some(after) = answer.after.take() {
                        // Before the answer ends, so the pusher's next call
                        // sees it; off the worker, as it reads git and the records.
                        if let Err(e) = web::block(after).await {
                            tracing::warn!(error = ?e, "the bookkeeping of a push failed");
                        }
                    }
                    None
                }
                Ok(n) => {
                    buf.truncate(n);
                    Some((Ok(web::Bytes::from(buf)), Some(answer)))
                }
                Err(e) => Some((Err(e), None)),
            }
        })
    }
}

/// After a push: the repository was touched, and a first push into an
/// empty repository whose default branch it did not create makes the
/// branch it did push the default, as a clone would otherwise check out
/// nothing.
pub fn pushed(
    state: &State,
    repo: &Repo,
    dir: &std::path::Path,
    before: &[super::gitcmd::Ref],
    pusher: Option<&User>,
    preamble: &[u8],
) {
    let after = match state.git.refs(dir) {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(error = ?e, "could not read the refs after a push");
            return;
        }
    };
    let changes = super::gitcmd::Ref::changes(before, &after);
    if changes.is_empty() {
        return;
    }
    if let Err(e) = state.store.touch_repo(repo.id) {
        tracing::warn!(error = ?e, "could not record the push");
    }
    let names: Vec<&str> = after.iter().map(|r| r.name.as_str()).collect();
    if let Some(branch) = RefName::new_default(&names, &repo.default_branch) {
        let set = state.git.set_head(dir, &branch).and_then(|()| {
            state
                .store
                .update_repo(repo.id, None, None, None, Some(&branch))
        });
        if let Err(e) = set {
            tracing::warn!(error = ?e, "could not make the pushed branch the default");
        }
    }
    if let Some(pusher) = pusher {
        super::worktrees::record_push(state, repo, pusher, preamble);
    }
    super::pulls::after_push(state, repo, &changes);
    tracing::info!(
        repo = format!("{}/{}", repo.owner, repo.name),
        refs = changes.len(),
        "push"
    );
    // Mesh CI and anything else listening (`super::events`).
    let login = pusher.map_or_default(|u| u.login.as_str());
    super::events::pushed(repo, login, &changes);
}
