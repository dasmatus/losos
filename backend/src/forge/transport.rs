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
//! its stdout streamed back as the answer, as `git http-backend` and Forgejo
//! do. Protocol version 2 passes through in `Git-Protocol`.
//!
//! What this file adds is who may: reading needs read access, pushing write
//! access, and nobody (no token, no LosOS Login) is asked for credentials
//! with a 401, which is what makes git call its credential helper.

use super::db::{Permission, Repo, User};
use super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    UploadPack,
    ReceivePack,
}

impl Service {
    pub fn parse(s: &str) -> Option<Service> {
        match s {
            "git-upload-pack" => Some(Service::UploadPack),
            "git-receive-pack" => Some(Service::ReceivePack),
            _ => None,
        }
    }

    /// The git subcommand.
    pub fn command(self) -> &'static str {
        match self {
            Service::UploadPack => "upload-pack",
            Service::ReceivePack => "receive-pack",
        }
    }

    fn needs(self) -> Permission {
        match self {
            Service::UploadPack => Permission::Read,
            Service::ReceivePack => Permission::Write,
        }
    }
}

/// One pkt-line: four hex digits of length, then the payload.
pub fn pkt_line(payload: &str) -> Vec<u8> {
    format!("{:04x}{payload}", payload.len() + 4).into_bytes()
}

/// How much of a push's body is kept to read its commands and push
/// options: enough for hundreds of refs, never the pack.
const PREAMBLE_LIMIT: usize = 64 * 1024;

/// The flush packet.
pub const FLUSH: &[u8] = b"0000";

/// Whether the client asked for protocol version 2.
pub fn wants_v2(protocol: Option<&str>) -> bool {
    protocol.is_some_and(|p| p.split(':').any(|kv| kv.trim() == "version=2"))
}

/// A `Git-Protocol` value safe to hand git in its environment: what clients
/// send is `key=value` pairs joined by colons.
pub fn clean_protocol(value: &str) -> Option<String> {
    let ok = !value.is_empty()
        && value.len() < 256
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '=' | ':' | '.' | '-' | '_'));
    ok.then(|| value.to_string())
}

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
        .route(
            "/{owner}/{repo}/speedrun/refs",
            web::get().to(speedrun_refs),
        )
        .route(
            "/{owner}/{repo}/speedrun/upload",
            web::post().to(speedrun_upload),
        )
        .route(
            "/{owner}/{repo}/speedrun/receive",
            web::post().to(speedrun_receive),
        );
}

#[derive(serde::Deserialize)]
struct InfoRefsQuery {
    service: Option<String>,
}

/// The repository `owner`/`repo` names and what the caller may do there,
/// or the answer for a request that may not go on. A push to a repository
/// that does not exist makes it when the box allows push-to-create and it
/// is in the pusher's own namespace.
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

fn authorize(
    req: &HttpRequest,
    state: &State,
    owner: &str,
    repo: &str,
    service: Service,
    may_create: bool,
) -> Result<Allowed, Fail> {
    let caller = server::caller(req, state)?;
    let name = super::names::strip_git(repo);
    // `<name>.wiki.git` is the wiki of `<name>`, read and written by whoever
    // may read and write the repository (`super::wiki`).
    let (name, wiki) = match super::names::wiki_of(name) {
        Some(base) => (base, true),
        None => (name, false),
    };
    let may_create = may_create && !wiki;
    let (Ok(owner), Ok(name)) = (super::names::owner(owner), super::names::repo(name)) else {
        return Err(Fail::not_found("repository"));
    };
    if caller.user().is_none() && !caller.is_site_admin() && state.config.require_sign_in {
        return Err(Fail::unauthorized("Sign in to use LosOS Repos."));
    }
    let found = state.store.repo(owner, name)?;
    let repo = match found {
        Some(r) => r,
        None => {
            let own_namespace = caller
                .user()
                .is_some_and(|u| u.login.eq_ignore_ascii_case(owner));
            if may_create
                && state.config.push_create
                && own_namespace
                && caller.allows("repository", true)
            {
                let user = caller
                    .user()
                    .cloned()
                    .ok_or_else(|| Fail::unauthorized("Sign in to push."))?;
                super::api::create_repo(
                    state,
                    &user,
                    name,
                    "",
                    super::db::Visibility::from_private(state.config.default_private),
                    "main",
                    false,
                )
                .map_err(|e| Fail::bad(e.to_string()))?
            } else if caller.user().is_none() && !caller.is_site_admin() {
                // Nobody: maybe a private repository; ask who they are
                // rather than say whether it exists.
                return Err(Fail::unauthorized("Sign in to see this repository."));
            } else {
                return Err(Fail::not_found("repository"));
            }
        }
    };
    let access = caller.repo_access(&state.store, &repo)?;
    // A person from another box pushes to their own branches only, which
    // `rpc` checks before git sees the push.
    let own_branches = match service {
        Service::ReceivePack if access < service.needs() && !wiki => {
            caller.own_branches(&state.store, &repo)?
        }
        _ => None,
    };
    if access < service.needs() && own_branches.is_none() {
        if caller.user().is_none() && !caller.is_site_admin() {
            return Err(Fail::unauthorized("Sign in to use this repository."));
        }
        if access == Permission::None {
            return Err(Fail::not_found("repository"));
        }
        return Err(Fail::forbidden(
            "You may read this repository but not push to it.",
        ));
    }
    if wiki {
        let path = state.config.wiki_path(&repo.owner, &repo.name);
        if !path.join("HEAD").exists() {
            // The first push makes the wiki, as the first page saved in
            // the browser does.
            if service != Service::ReceivePack {
                return Err(Fail::not_found("wiki"));
            }
            state.git.init_bare(&path, super::wiki::BRANCH)?;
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

/// The most a push kept to its author's own branches may carry: it is read
/// whole before git sees it.
const OWN_BRANCHES_LIMIT: usize = 64 * 1024 * 1024;

/// The refs a push's command list names, or `None` when the request does
/// not start with one.
pub fn pushed_refs(body: &[u8]) -> Option<Vec<String>> {
    let mut refs = Vec::new();
    let mut at = 0;
    loop {
        let len = std::str::from_utf8(body.get(at..at + 4)?)
            .ok()
            .and_then(|h| usize::from_str_radix(h, 16).ok())?;
        if len == 0 {
            return Some(refs);
        }
        if len < 4 {
            return None;
        }
        let line = body.get(at + 4..at + len)?;
        let line = line.split(|b| *b == 0).next()?;
        let line = std::str::from_utf8(line).ok()?.trim_end_matches('\n');
        // `<old> <new> <ref>`; a push certificate or shallow line is not
        // a command, and is refused rather than read around.
        let mut parts = line.splitn(3, ' ');
        let (Some(old), Some(new), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
            return None;
        };
        if old.len() < 40 || new.len() < 40 {
            return None;
        }
        refs.push(name.to_string());
        at += len;
    }
}

/// The capabilities a push asks for, after the NUL of its first command.
pub fn push_capabilities(body: &[u8]) -> Vec<String> {
    let Some(len) = body
        .get(..4)
        .and_then(|h| std::str::from_utf8(h).ok())
        .and_then(|h| usize::from_str_radix(h, 16).ok())
        .filter(|len| *len > 4)
    else {
        return Vec::new();
    };
    let Some(line) = body.get(4..len) else {
        return Vec::new();
    };
    let Some(nul) = line.iter().position(|b| *b == 0) else {
        return Vec::new();
    };
    String::from_utf8_lossy(&line[nul + 1..])
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// The answer to a push refused before git saw it, as git reads one: every
/// ref `ng` with the reason, so `git push` prints the reason beside each
/// ref instead of a bare HTTP status. Inside the side band when the client
/// asked for it, with the reason once more as a `remote:` line.
pub fn refused_push(refs: &[String], caps: &[String], reason: &str) -> Vec<u8> {
    let reason = reason.replace(['\n', '\r'], " ");
    let mut report = pkt_line("unpack ok\n");
    for r in refs {
        report.extend(pkt_line(&format!("ng {r} {reason}\n")));
    }
    report.extend_from_slice(FLUSH);
    let band = if caps.iter().any(|c| c == "side-band-64k") {
        65515
    } else if caps.iter().any(|c| c == "side-band") {
        995
    } else {
        return report;
    };
    let mut out = Vec::new();
    let mut packet = |channel: u8, data: &[u8]| {
        out.extend(format!("{:04x}", data.len() + 5).into_bytes());
        out.push(channel);
        out.extend_from_slice(data);
    };
    packet(2, format!("{reason}\n").as_bytes());
    for chunk in report.chunks(band) {
        packet(1, chunk);
    }
    out.extend_from_slice(FLUSH);
    out
}

fn internal<E: std::fmt::Debug>(e: E) -> HttpResponse {
    use actix_web::ResponseError;
    tracing::error!(error = ?e, "LosOS Repos could not answer");
    Fail::new(
        actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
        "LosOS Repos could not answer.",
    )
    .error_response()
}

fn protocol(req: &HttpRequest) -> Option<String> {
    req.headers()
        .get("git-protocol")
        .and_then(|v| v.to_str().ok())
        .and_then(clean_protocol)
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
    let mut body = Vec::new();
    if !wants_v2(protocol.as_deref()) {
        body.extend(pkt_line(&format!("# service=git-{}\n", service.command())));
        body.extend(FLUSH);
    }
    body.extend(out);
    HttpResponse::Ok()
        .content_type(format!(
            "application/x-git-{}-advertisement",
            service.command()
        ))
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
    let expected = format!("application/x-git-{}-request", service.command());
    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if content_type != expected {
        return HttpResponse::UnsupportedMediaType()
            .json(server::message(&format!("Expected {expected}.")));
    }
    let gzip = req
        .headers()
        .get("content-encoding")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("gzip") || v.eq_ignore_ascii_case("x-gzip"));

    // A push kept to its author's own branches is read whole and its
    // commands checked before git sees any of it.
    let mut whole: Option<Vec<u8>> = None;
    if let Some(prefix) = &own_branches {
        let mut raw = Vec::new();
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else {
                return HttpResponse::BadRequest().json(server::message("The push broke off."));
            };
            raw.extend_from_slice(&chunk);
            if raw.len() > OWN_BRANCHES_LIMIT {
                return HttpResponse::PayloadTooLarge()
                    .json(server::message("The push is too large."));
            }
        }
        if gzip {
            use std::io::Read;
            let mut out = Vec::new();
            let mut d = flate2::read::GzDecoder::new(&raw[..]).take(OWN_BRANCHES_LIMIT as u64 + 1);
            if d.read_to_end(&mut out).is_err() || out.len() > OWN_BRANCHES_LIMIT {
                return HttpResponse::BadRequest().json(server::message("The push is not gzip."));
            }
            raw = out;
        }
        let refs = pushed_refs(&raw).filter(|refs| !refs.is_empty());
        let ok = refs.as_ref().is_some_and(|refs| {
            refs.iter()
                .all(|r| r.starts_with(prefix.as_str()) && r.len() > prefix.len())
        });
        if !ok {
            let branch = prefix.trim_start_matches("refs/heads/");
            let reason = format!(
                "You may push only to branches under {branch} here: name yours {branch}<name>."
            );
            return match refs {
                Some(refs) => HttpResponse::Ok()
                    .content_type("application/x-git-receive-pack-result")
                    .insert_header(("Cache-Control", "no-cache"))
                    .body(refused_push(&refs, &push_capabilities(&raw), &reason)),
                None => HttpResponse::Forbidden().json(server::message(&reason)),
            };
        }
        whole = Some(raw);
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
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return internal("git has no pipes");
    };

    // The start of a push's body, kept for its push options (the worktree
    // it came from, `worktrees.rs`).
    let preamble = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let keep = (service == Service::ReceivePack).then(|| preamble.clone());

    // The request body into git, unzipped on the way when it came gzipped.
    actix_web::rt::spawn(async move {
        if let Some(whole) = whole {
            if let Some(keep) = &keep {
                let mut k = keep.lock().unwrap_or_else(|p| p.into_inner());
                k.extend_from_slice(&whole[..whole.len().min(PREAMBLE_LIMIT)]);
            }
            let _ = stdin.write_all(&whole).await;
            let _ = stdin.shutdown().await;
            return;
        }
        let mut decoder = gzip.then(|| flate2::write::GzDecoder::new(Vec::new()));
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else { return };
            let bytes = match decoder.as_mut() {
                Some(d) => {
                    use std::io::Write;
                    if d.write_all(&chunk).is_err() {
                        return;
                    }
                    std::mem::take(d.get_mut())
                }
                None => chunk.to_vec(),
            };
            if let Some(keep) = &keep {
                let mut k = keep.lock().unwrap_or_else(|p| p.into_inner());
                if k.len() < PREAMBLE_LIMIT {
                    let room = PREAMBLE_LIMIT - k.len();
                    k.extend_from_slice(&bytes[..bytes.len().min(room)]);
                }
            }
            if stdin.write_all(&bytes).await.is_err() {
                return;
            }
        }
        if let Some(d) = decoder {
            if let Ok(rest) = d.finish() {
                let _ = stdin.write_all(&rest).await;
            }
        }
        let _ = stdin.shutdown().await;
    });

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
            super::store::import_later(&state.config, &dir);
            if let Some(before) = before {
                let preamble = preamble.lock().unwrap_or_else(|p| p.into_inner());
                pushed(&state, &repo, &dir, &before, pusher.as_ref(), &preamble)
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
        .content_type(format!("application/x-git-{}-result", service.command()))
        .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
        .streaming(body)
}

// ── speedrun's own protocol ─────────────────────────────────────────────────
//
// A repository's speedrun store (`super::store`) answers speedrun clients
// directly: `speedrun serve refs|upload|receive` stdin to stdout, piped
// the way git's service calls are. A push lands in the store and is
// exported to the `.git` before the answer ends, so git clients, the pages
// and every push's bookkeeping see it at once.

fn git_only() -> HttpResponse {
    HttpResponse::NotFound().json(server::message("This box serves git only."))
}

async fn speedrun_refs(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> HttpResponse {
    let (owner, repo) = path.into_inner();
    let bin = match state.config.speedrun.clone() {
        Some(b) => b,
        None => return git_only(),
    };
    let dir = match authorize(&req, &state, &owner, &repo, Service::UploadPack, false) {
        Ok(v) => v.dir,
        Err(fail) => return actix_web::ResponseError::error_response(&fail),
    };
    let out = tokio::process::Command::new(bin)
        .args(["serve", "refs", "--store"])
        .arg(super::store::store_of(&dir))
        .arg("--git-dir")
        .arg(&dir)
        .env("RUST_LOG", "error")
        .env("PATH", super::store::tool_path(&state.config))
        .stdin(std::process::Stdio::null())
        .output()
        .await;
    match out {
        Ok(o) if o.status.success() => HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
            .body(o.stdout),
        Ok(o) => internal(String::from_utf8_lossy(&o.stderr).into_owned()),
        Err(e) => internal(e),
    }
}

async fn speedrun_upload(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    payload: web::Payload,
    state: web::Data<State>,
) -> HttpResponse {
    speedrun_rpc(req, path, payload, state, Service::UploadPack).await
}

async fn speedrun_receive(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    payload: web::Payload,
    state: web::Data<State>,
) -> HttpResponse {
    speedrun_rpc(req, path, payload, state, Service::ReceivePack).await
}

async fn speedrun_rpc(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    mut payload: web::Payload,
    state: web::Data<State>,
    service: Service,
) -> HttpResponse {
    let (owner, repo_name) = path.into_inner();
    let bin = match state.config.speedrun.clone() {
        Some(b) => b,
        None => return git_only(),
    };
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
    if own_branches.is_some() {
        // Kept to their own branches: checked on git's push commands.
        return HttpResponse::Forbidden()
            .json(server::message("Push to your branches here with git."));
    }
    let content_type = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if content_type != "application/x-speedrun" {
        return HttpResponse::UnsupportedMediaType()
            .json(server::message("Expected application/x-speedrun."));
    }
    let receive = service == Service::ReceivePack;
    let before = if receive && !wiki {
        match state.git.refs(&dir) {
            Ok(r) => Some(r),
            Err(e) => return internal(e),
        }
    } else {
        None
    };
    let verb = if receive { "receive" } else { "upload" };
    let mut cmd = tokio::process::Command::new(bin);
    cmd.args(["serve", verb, "--store"])
        .arg(super::store::store_of(&dir));
    // The store answers for the `.git` too: speedrun takes in what git
    // received meanwhile first, and after a push brings the `.git` in
    // line before it writes the answer.
    cmd.arg("--git-dir").arg(&dir);
    cmd.env("RUST_LOG", "error")
        .env("PATH", super::store::tool_path(&state.config))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .kill_on_drop(true);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return internal(e),
    };
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return internal("speedrun has no pipes");
    };
    actix_web::rt::spawn(async move {
        while let Some(chunk) = payload.next().await {
            let Ok(chunk) = chunk else { return };
            if stdin.write_all(&chunk).await.is_err() {
                return;
            }
        }
        let _ = stdin.shutdown().await;
    });
    // As with git: nothing back before speedrun has read the request.
    let mut stdout = stdout;
    let mut first = vec![0u8; 64 * 1024];
    let n = match stdout.read(&mut first).await {
        Ok(n) => n,
        Err(e) => return internal(e),
    };
    first.truncate(n);
    if n == 0 {
        // Nothing to say is only right from a speedrun that succeeded.
        match child.wait().await {
            Ok(status) if status.success() => {}
            Ok(status) => return internal(format!("speedrun serve {verb} exited {status}")),
            Err(e) => return internal(e),
        }
    }

    let state = state.into_inner();
    let after = receive.then(|| {
        let state = state.clone();
        let dir = dir.clone();
        move || {
            if let Some(before) = before {
                pushed(&state, &repo, &dir, &before, pusher.as_ref(), &[]);
            }
            tracing::info!(repo = %dir.display(), "speedrun push");
        }
    });
    let rest = Answer {
        stdout,
        child: Some(child),
        after: after.map(|f| Box::new(f) as Box<dyn FnOnce() + Send>),
    }
    .into_stream();
    let head = futures_util::stream::iter(
        (!first.is_empty()).then(|| Ok::<_, std::io::Error>(web::Bytes::from(first))),
    );
    HttpResponse::Ok()
        .content_type("application/x-speedrun")
        .insert_header(("Cache-Control", "no-cache, max-age=0, must-revalidate"))
        .streaming(head.chain(rest))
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
                                tracing::warn!(%status, "git ended with an error")
                            }
                            Err(e) => tracing::warn!(error = ?e, "could not wait for git"),
                            _ => {}
                        }
                    }
                    if let Some(after) = answer.after.take() {
                        // Before the answer ends, so the pusher's next call
                        // sees it; off the worker, as it reads git and SQLite.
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
    let changes = super::gitcmd::ref_changes(before, &after);
    if changes.is_empty() {
        return;
    }
    if let Err(e) = state.store.touch_repo(repo.id) {
        tracing::warn!(error = ?e, "could not record the push");
    }
    let default = format!("refs/heads/{}", repo.default_branch);
    if !after.iter().any(|r| r.name == default) {
        if let Some(first) = after.iter().find(|r| r.name.starts_with("refs/heads/")) {
            let branch = first.name.trim_start_matches("refs/heads/").to_string();
            let set = state.git.set_head(dir, &branch).and_then(|_| {
                state
                    .store
                    .update_repo(repo.id, None, None, None, Some(&branch))
            });
            if let Err(e) = set {
                tracing::warn!(error = ?e, "could not make the pushed branch the default");
            }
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
    let login = pusher.map(|u| u.login.as_str()).unwrap_or_default();
    super::events::pushed(repo, login, &changes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_push_names_every_ref_with_the_reason_in_the_band_git_asked_for() {
        let zero = "0".repeat(40);
        let a = "a".repeat(40);
        let mut body = pkt_line(&format!(
            "{zero} {a} refs/heads/main\0report-status side-band-64k quiet\n"
        ));
        body.extend(pkt_line(&format!("{zero} {a} refs/heads/hours\n")));
        body.extend_from_slice(FLUSH);
        let caps = push_capabilities(&body);
        assert_eq!(caps, ["report-status", "side-band-64k", "quiet"]);
        let refs = pushed_refs(&body).unwrap();

        let plain = refused_push(&refs, &[], "Not\nhere.");
        let mut want = pkt_line("unpack ok\n");
        want.extend(pkt_line("ng refs/heads/main Not here.\n"));
        want.extend(pkt_line("ng refs/heads/hours Not here.\n"));
        want.extend_from_slice(FLUSH);
        assert_eq!(plain, want);

        // In the side band: the reason on 2, the report on 1, then a flush.
        let banded = refused_push(&refs, &caps, "Not\nhere.");
        let mut expect = b"000f\x02Not here.\n".to_vec();
        expect.extend(format!("{:04x}", want.len() + 5).into_bytes());
        expect.push(1);
        expect.extend_from_slice(&want);
        expect.extend_from_slice(FLUSH);
        assert_eq!(banded, expect);
        assert!(push_capabilities(b"0000").is_empty());
    }

    #[test]
    fn pkt_lines_carry_their_own_length() {
        assert_eq!(
            pkt_line("# service=git-upload-pack\n"),
            b"001e# service=git-upload-pack\n".to_vec()
        );
        assert_eq!(pkt_line(""), b"0004".to_vec());
    }

    #[test]
    fn protocol_v2_is_seen_and_odd_values_dropped() {
        assert!(wants_v2(Some("version=2")));
        assert!(wants_v2(Some("object-format=sha1:version=2")));
        assert!(!wants_v2(Some("version=1")));
        assert!(!wants_v2(None));
        assert_eq!(clean_protocol("version=2").as_deref(), Some("version=2"));
        assert_eq!(clean_protocol("version=2\nX=1"), None);
        assert_eq!(clean_protocol("$(reboot)"), None);
        assert_eq!(clean_protocol(""), None);
    }

    #[test]
    fn services_are_the_two_smart_ones() {
        assert_eq!(Service::parse("git-upload-pack"), Some(Service::UploadPack));
        assert_eq!(
            Service::parse("git-receive-pack"),
            Some(Service::ReceivePack)
        );
        assert_eq!(Service::parse("git-upload-archive"), None);
        assert_eq!(Service::parse("upload-pack"), None);
    }
}
