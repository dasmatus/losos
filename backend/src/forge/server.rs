//! The listeners, the shared state, and what happens once at start.

use super::auth::{self, Caller};
use super::db::Store;
use super::fail::Challenge;
pub use super::fail::Fail;
use super::gitcmd::Git;
use super::Config;
use actix_web::middleware::from_fn;
use actix_web::{web, App, HttpRequest, HttpServer};
use losos_forge_core::access::{AdminToken, Refusal, Sender};
use losos_forge_core::Names;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The request headers nginx names the person in (`modules/app-sign-in.nix`).
pub const HEADER_USER: &str = "x-losos-cloud-user";
pub const HEADER_NAME: &str = "x-losos-cloud-name";
pub const HEADER_EMAIL: &str = "x-losos-cloud-email";
/// The administrator acting as a person (lososd, for the owner).
pub const HEADER_AS: &str = "x-losos-as";

/// What every handler shares.
pub struct State {
    pub config: Config,
    pub store: Store,
    pub git: Git,
    /// SHA-256 of the admin token.
    pub admin_hash: String,
    /// LosOS Reviewer's model and its worker's bell.
    pub reviewer: super::reviewer::worker::Handle,
}

/// Which listener a request came in on.
#[derive(Debug, Clone, Copy)]
pub struct Listener {
    /// The socket only nginx opens: the person header is believed.
    pub trusted: bool,
}

/// Where the process listens.
#[derive(Debug, Clone)]
pub struct Listen {
    /// `/run/losos-repos/http.sock`, for nginx.
    pub socket: Option<PathBuf>,
    /// `127.0.0.1:3000`, tokens only.
    pub tcp: Option<String>,
    /// `/run/losos-repos-peers/internal.sock`, for services on the box
    /// (`super::internal`). Its directory is the gate.
    pub internal: Option<PathBuf>,
}

fn header<'a>(req: &'a HttpRequest, name: &str) -> Option<std::borrow::Cow<'a, str>> {
    req.headers()
        .get(name)
        .map(|v| String::from_utf8_lossy(v.as_bytes()))
        .filter(|v| !v.trim().is_empty())
}

/// Who sent `req`, or why they are turned away.
pub(crate) fn caller(req: &HttpRequest, state: &State) -> Result<Caller, Fail> {
    let trusted = req
        .app_data::<web::Data<Listener>>()
        .is_some_and(|l| l.trusted);
    let user = header(req, HEADER_USER);
    let name = header(req, HEADER_NAME);
    let email = header(req, HEADER_EMAIL);
    let person = user.as_deref().map(|u| {
        (
            u.trim(),
            name.as_deref().unwrap_or("").trim(),
            email.as_deref().unwrap_or("").trim(),
        )
    });
    let authorization = header(req, "authorization");
    let act_as = header(req, HEADER_AS);
    // The pages act for the person nginx names; a page of another site
    // must not, whatever cookie the browser sends along.
    if trusted && person.is_some() && authorization.is_none() && cross_site(req) {
        return Err(Sender::refusal().into());
    }
    match auth::resolve(
        &state.store,
        &state.admin_hash,
        trusted,
        person,
        authorization.as_deref(),
        act_as.as_deref(),
    ) {
        Ok(Ok(c)) => Ok(c),
        Ok(Err(refused)) => Err(Refusal::from(refused).into()),
        Err(e) => Err(e.into()),
    }
}

/// Whether a page of another site sent `req` ([`Sender::is_another_site`]).
pub(crate) fn cross_site(req: &HttpRequest) -> bool {
    Sender {
        method: req.method().as_str(),
        fetch_site: header(req, "sec-fetch-site").as_deref(),
        origin: header(req, "origin").as_deref(),
        host: &header(req, "host").unwrap_or_default(),
    }
    .is_another_site()
}

pub(crate) fn message(text: &str) -> serde_json::Value {
    serde_json::json!({ "message": text })
}

/// The admin token: read it, or make it on the first start. 0600, in the
/// state directory, which only this service and root can enter. A file
/// [`AdminToken::read`] does not take is replaced by a fresh one.
pub(crate) fn ensure_admin_token(path: &Path) -> anyhow::Result<String> {
    if let Ok(existing) = std::fs::read_to_string(path) {
        if let Some(token) = AdminToken::read(&existing) {
            return Ok(token.to_string());
        }
        tracing::warn!(
            file = %path.display(),
            "the admin token file does not hold a token-shaped secret; making a new one"
        );
    }
    let token = super::db::new_token()?;
    let tmp = path.with_extension("new");
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(token.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(token)
}

/// Take in every repository on disk that has no record: one moved over
/// from another tree, or one restored from a backup. Each becomes a
/// private repository of the account its folder names, made if missing.
pub(crate) fn adopt_repositories(state: &State) -> anyhow::Result<usize> {
    let root = state.config.repositories();
    let Ok(owners) = std::fs::read_dir(&root) else {
        return Ok(0);
    };
    let mut adopted = 0;
    for owner_dir in owners.flatten() {
        let owner = owner_dir.file_name().to_string_lossy().into_owned();
        if Names::owner(&owner).is_err() || !owner_dir.path().is_dir() {
            continue;
        }
        let Ok(repos) = std::fs::read_dir(owner_dir.path()) else {
            continue;
        };
        for repo_dir in repos.flatten() {
            let file = repo_dir.file_name().to_string_lossy().into_owned();
            let Some(name) = file.strip_suffix(".git") else {
                continue;
            };
            // A wiki is its repository's, not a record of its own; it only
            // needs old hooks out before anyone pushes to it.
            if Names::wiki_of(name).is_some() {
                if repo_dir.path().join("HEAD").exists() {
                    if let Err(e) = clear_hooks(&repo_dir.path()) {
                        tracing::warn!(wiki = %repo_dir.path().display(), error = ?e, "could not clear hooks");
                    }
                }
                continue;
            }
            if Names::repo(name).is_err() || !repo_dir.path().join("HEAD").exists() {
                continue;
            }
            if state.store.repo(&owner, name)?.is_some() {
                continue;
            }
            let user = state.store.ensure_user(&owner, "", "")?;
            let branch = state
                .git
                .run(&repo_dir.path(), &["symbolic-ref", "--short", "HEAD"])
                .map_or_else(|_| "main".to_string(), |s| s.trim().to_string());
            state.store.create_repo(
                user.id,
                name,
                "",
                super::db::Visibility::Private,
                &branch,
                None,
            )?;
            if let Err(e) = clear_hooks(&repo_dir.path()) {
                tracing::warn!(repo = %repo_dir.path().display(), error = ?e, "could not clear hooks");
            }
            if let Err(e) = state.git.configure(&repo_dir.path()) {
                tracing::warn!(repo = %repo_dir.path().display(), error = ?e, "could not configure");
            }
            tracing::info!(
                owner = owner.as_str(),
                repo = name,
                "took in a repository found on disk"
            );
            adopted += 1;
        }
    }
    Ok(adopted)
}

/// Take out every hook a repository came with but git's own `*.sample`
/// files. Hooks that call a binary that is not here would refuse every push.
pub(crate) fn clear_hooks(repo: &std::path::Path) -> std::io::Result<()> {
    let Ok(entries) = std::fs::read_dir(repo.join("hooks")) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "sample") {
            continue;
        }
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Every route, for one listener.
pub fn routes(cfg: &mut web::ServiceConfig) {
    super::graph::Graph::routes(cfg);
    super::transport::routes(cfg);
}

/// Open the state, then serve until stopped.
/// # Errors
/// When the work it names fails; the error says why.
pub fn run(config: Config, listen: Listen) -> anyhow::Result<()> {
    std::fs::create_dir_all(config.repositories())?;
    let store = Store::open(&config.database())?;
    let admin = ensure_admin_token(&config.admin_token_file())?;
    let git = Git::new(&config.git, &config.state_dir).with_hooks(config.hooks.clone());
    let state = web::Data::new(State {
        admin_hash: super::db::token_hash(&admin),
        config,
        store,
        git,
        reviewer: super::reviewer::worker::Handle::from_env(),
    });
    super::reviewer::worker::start(state.clone())?;
    if state.config.speedrun.is_some() {
        // The first start after the switch imports every repository;
        // that can take a while, and the hook keeps pushes in step
        // meanwhile (the store's lock orders the two).
        let reconciling = state.clone();
        std::thread::spawn(move || {
            let done = super::store::Stores(&reconciling.config).reconcile();
            tracing::info!(
                ok = done.ok,
                failed = done.failed,
                "speedrun stores reconciled"
            );
        });
    }
    let adopted = adopt_repositories(&state)?;
    if adopted > 0 {
        tracing::info!(adopted, "repositories taken in from disk");
    }
    if super::seed::configured() {
        // A clone of the upstream can be large and the network slow: the
        // listeners come up without waiting for it, and the record says
        // whether it has landed.
        let seeding = state.clone();
        std::thread::spawn(move || super::seed::ensure(&seeding));
    }
    // Repository issues from before the tracker.
    super::tracker::adopt::adopt_repo_issues(&state.store)?;
    super::tracker::hooks::start(state.clone())?;

    actix_web::rt::System::new().block_on(async move {
        let mut servers = Vec::new();
        if let Some(path) = listen.socket {
            let _ = std::fs::remove_file(&path);
            let data = state.clone();
            let server = HttpServer::new(move || {
                App::new()
                    .app_data(data.clone())
                    .app_data(web::Data::new(Listener { trusted: true }))
                    .configure(routes)
                    .wrap(from_fn(Challenge::for_programs))
            })
            .bind_uds(&path)?;
            // nginx is in this service's group (modules/repos.nix); nobody
            // else may open the socket that believes the person header.
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o660))?;
            tracing::info!(socket = %path.display(), "listening for nginx");
            servers.push(server.run());
        }
        if let Some(addr) = listen.tcp {
            let data = state.clone();
            let server = HttpServer::new(move || {
                App::new()
                    .app_data(data.clone())
                    .app_data(web::Data::new(Listener { trusted: false }))
                    .configure(routes)
                    .wrap(from_fn(Challenge::for_programs))
            })
            .bind(&addr)?;
            tracing::info!(address = addr.as_str(), "listening for tokens");
            servers.push(server.run());
        }
        if let Some(path) = listen.internal {
            let _ = std::fs::remove_file(&path);
            let data = state.clone();
            let server = HttpServer::new(move || {
                App::new()
                    .app_data(data.clone())
                    .app_data(web::JsonConfig::default().limit(64 * 1024))
                    .configure(super::internal::routes)
            })
            .bind_uds(&path)?;
            // Anyone who can enter the directory may connect: modules/repos.nix
            // makes it 0750 for losos-repos and the losos-repos-peers group.
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666))?;
            tracing::info!(socket = %path.display(), "listening for services on the box");
            servers.push(server.run());
        }
        if servers.is_empty() {
            anyhow::bail!("nothing to listen on: give --socket or --listen");
        }
        for result in futures_util::future::join_all(servers).await {
            result?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test]
    fn the_admin_token_file_must_hold_a_token_shaped_secret() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("admin-token");
        // A token the box made goes on working.
        let made = super::super::db::new_token().unwrap();
        std::fs::write(&p, format!("{made}\n")).unwrap();
        assert_eq!(ensure_admin_token(&p).unwrap(), made);
        // A file that is not a token (a config dump, a note) is replaced.
        for junk in ["", "a short one", "line one\nline two\nanother line"] {
            std::fs::write(&p, junk).unwrap();
            let t = ensure_admin_token(&p).unwrap();
            assert_eq!(t.len(), 40);
            assert!(t.bytes().all(|b| b.is_ascii_alphanumeric()));
            assert_eq!(ensure_admin_token(&p).unwrap(), t, "kept after the remake");
        }
    }

    #[test]
    fn a_sender_is_read_from_its_headers() {
        let post = || TestRequest::post().insert_header(("host", "box.local"));
        let sent = |request: TestRequest| cross_site(&request.to_http_request());
        assert!(sent(post().insert_header(("sec-fetch-site", "cross-site"))));
        assert!(sent(
            post().insert_header(("origin", "https://evil.example"))
        ));
        assert!(!sent(post().insert_header(("origin", "https://box.local"))));
        assert!(!sent(post()), "git sends neither");
        let get = TestRequest::get().insert_header(("sec-fetch-site", "cross-site"));
        assert!(!sent(get), "a GET changes nothing");
    }
}
