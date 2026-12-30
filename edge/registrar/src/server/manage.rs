//! The page a company's admins look after their boxes from.
//!
//! A local edge gateway manages the boxes joined to it: it keeps one set of
//! settings the same on all of them (`fleet`), and shows and changes each
//! box's apps. The box decides, not the edge: it was connected to this
//! gateway by its own administrator (`backend/edge-core/src/manage.rs`), it
//! says so on its heartbeats (`crate::announce`, `managed`), and every call
//! is relayed into the box through the box's own tunnel, where lososd checks
//! the gateway, the box's proxy token and what the edge may use
//! (`backend/sections.json`, `edge`) again. An official edge never runs
//! this: `open_manage` refuses, and so does the box.
//!
//! Routes, outside the API's 16 KiB body cap and 5 s budget because an app
//! install or a store search on the box takes longer:
//!
//! ```text
//! GET  /manage/                         the page (--manage-ui), no sign-in
//! GET  /manage/api/boxes                Bearer <key>: every box, and whether it is managed
//! GET|POST /manage/api/boxes/{id}/api/… Bearer <key>: relayed to the box's lososd
//! GET  /manage/api/statistics           Bearer <key>: what Traefik counted (`crate::stats`)
//! GET|POST /manage/api/fleet            Bearer <key>: the settings of all boxes (`fleet`)
//! GET|POST /manage/api/fleet/boxes/{id} Bearer <key>: one box's own values
//! …      /manage/api/gateway…           Bearer <key>: the gateway's own settings
//!                                       (`gateway`)
//! GET|POST|DELETE /manage/api/admins…   Bearer <key>: the admins (`admins`)
//! GET|POST /manage/api/sign-in…         an admin's way in (`sign_in`)
//! POST /manage/api/graphql              Bearer <key>: all but the relay, as GraphQL (`graph`)
//! ```
//!
//! The statistics need `--manage-traefik-metrics URL`; without it, `reason` says so.
//!
//! `<key>` is the manage key or the token of an admin's session (`staff`).
//! The key is 64 hex characters in `--manage-key-file`, made on the first
//! start if missing; the gateway's screen shows it, since the gateway has no
//! shell to read it from (`modules/edge-gateway.nix`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path as UrlPath, RawQuery, State};
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use miette::{miette, Context, IntoDiagnostic, Result};
use tokio::sync::Semaphore;

use super::{ct_eq, lookup_tenant, AppState};

mod admins;
mod box_call;
mod fleet;
mod gateway;
mod graph;
mod page;
mod sign_in;
mod staff;
use crate::action::Action;
use crate::opts::ManageOpts;
use crate::stats::{self, Reading, Ring};
use box_call::{Answer, ManagedBox};
use staff::{Staff, Who};

/// The name a box's nginx serves the edge on (`modules/proxy.nix`,
/// `manageHost`). `.invalid` never resolves, so nothing but this relay asks
/// for it.
pub(crate) const BOX_HOST: &str = "losos-manage.invalid";

/// A settings change or an app install is a small JSON document; a store
/// search answer is the biggest thing that comes back, and that is the box's
/// to bound.
const MAX_RELAY_BODY: usize = 256 * 1024;

/// How long one relayed call may take: an app install waits for Helm to
/// fetch a chart, a store search for the store.
const RELAY_TIMEOUT: Duration = Duration::from_mins(2);

/// Relayed calls in flight at once, apart from the API's own cap.
const MAX_RELAYS: usize = 16;

/// The key, the page's files and which boxes said they are managed.
pub(crate) struct Manage {
    key: String,
    graph: losos_graph::Schema,
    ui: Option<PathBuf>,
    /// Box id to when it last said on a heartbeat that it joined this edge. Live state only, like the relay passes: every box
    /// repeats it on each heartbeat, and a box that stops saying it drops
    /// off within one heartbeat TTL.
    managed: std::sync::Mutex<HashMap<String, Instant>>,
    relays: Semaphore,
    http: reqwest::Client,
    /// Traefik's Prometheus endpoint, and what was read from it.
    metrics: Option<String>,
    stats: std::sync::Mutex<Ring>,
    /// The settings this edge keeps the same on its boxes.
    fleet: fleet::Fleet,
    /// The admins with a name, and who is signed in.
    staff: Staff,
}

impl Manage {
    /// What runs beside the page: Traefik's counters, and the boxes' settings.
    pub(super) async fn background(self: Arc<Self>, state: AppState) {
        tokio::join!(scrape_loop(self.clone()), fleet::Keeper::run(&state, &self));
    }

    /// Read the key, or make it when the file is missing.
    ///
    /// # Errors
    /// The key file cannot be read or written, or holds something that is
    /// not a key.
    pub(crate) fn load(opts: &ManageOpts) -> Result<Self> {
        let key = load_or_make_key(Path::new(opts.key_file()))?;
        let http = reqwest::Client::builder()
            .timeout(RELAY_TIMEOUT)
            // The box is on this host's loopback, through its tunnel; a proxy
            // in the environment must never see the box's token.
            .no_proxy()
            .user_agent(concat!("losos-registrar/", env!("CARGO_PKG_VERSION")))
            .build()
            .into_diagnostic()
            .wrap_err("build the relay client")?;
        Ok(Manage {
            key,
            graph: graph::ManageApi::schema().into_diagnostic()?,
            ui: opts.ui_dir().as_ref().map(PathBuf::from),
            managed: std::sync::Mutex::new(HashMap::new()),
            relays: Semaphore::new(MAX_RELAYS),
            http,
            metrics: opts.traefik_metrics().clone(),
            stats: std::sync::Mutex::new(Ring::default()),
            fleet: fleet::Fleet::load(&Path::new(opts.key_file()).with_file_name("fleet.json"))?,
            staff: Staff::load(&Path::new(opts.key_file()).with_file_name("admins.json"))?,
        })
    }

    /// What a heartbeat said about management.
    pub(crate) fn record(&self, id: &str, managed: bool) {
        let mut map = self
            .managed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if managed {
            map.insert(id.to_string(), Instant::now());
        } else {
            map.remove(id);
        }
    }

    fn is_managed(&self, id: &str, ttl: Duration) -> bool {
        self.managed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(id)
            .is_some_and(|at| at.elapsed() <= ttl)
    }

    /// The boxes this edge manages now.
    fn managed_now(&self, ttl: Duration) -> Vec<String> {
        let map = self
            .managed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let live = map.iter().filter(|(_, at)| at.elapsed() <= ttl);
        live.map(|(id, _)| id.clone()).collect()
    }

    /// Who sent these headers: the manage key, or an admin's session.
    fn who(&self, headers: &HeaderMap) -> Option<Who> {
        let token = Staff::bearer(headers)?;
        if ct_eq(token, &self.key) {
            return Some(Who::Key);
        }
        self.staff.door().who(token, unix_now()).map(Who::Admin)
    }

    fn signed_in(&self, headers: &HeaderMap) -> bool {
        self.who(headers).is_some()
    }
}

fn load_or_make_key(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let key = text.trim().to_string();
            if key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()) {
                Ok(key)
            } else {
                Err(miette!(
                    "{} does not hold a key (64 hex characters)",
                    path.display()
                ))
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            use ring::rand::SecureRandom;
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let mut bytes = [0u8; 32];
            ring::rand::SystemRandom::new()
                .fill(&mut bytes)
                .map_err(|_| miette!("the system random source failed"))?;
            let key = crate::identity::to_hex(&bytes);
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("create {}", dir.display()))?;
            }
            let tmp = path.with_extension("new");
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)
                .into_diagnostic()
                .wrap_err_with(|| format!("write {}", tmp.display()))?;
            writeln!(f, "{key}").into_diagnostic()?;
            f.sync_all().into_diagnostic()?;
            std::fs::rename(&tmp, path)
                .into_diagnostic()
                .wrap_err_with(|| format!("write {}", path.display()))?;
            tracing::info!(target: Action::Serve.target(), "made the manage key at {}", path.display());
            Ok(key)
        }
        Err(e) => Err(e)
            .into_diagnostic()
            .wrap_err_with(|| format!("read {}", path.display())),
    }
}

fn plain(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "error": message }))).into_response()
}

fn off() -> Response {
    plain(StatusCode::NOT_FOUND, "this edge does not manage boxes")
}

fn unauthorized() -> Response {
    plain(
        StatusCode::UNAUTHORIZED,
        "sign in as an admin of this edge, or with its manage key",
    )
}

/// The routes, with their own body cap and concurrency, merged outside the
/// API's guard (see the module docs).
pub(super) fn router(state: AppState) -> Router {
    Router::new()
        .route("/manage", get(|| async { Redirect::permanent("/manage/") }))
        .route(
            "/manage/api/boxes/{id}/api/{*rest}",
            get(relay).post(relay).put(relay).delete(relay),
        )
        .route("/manage/", get(page::Page::index))
        .route("/manage/{*file}", get(page::Page::file))
        // The page's scripts, styles and pictures are the admin UI's shared
        // ones, at the root as the box serves them.
        .route("/assets/{*file}", get(page::Page::asset))
        .route("/theme-boot.js", get(page::Page::theme_boot))
        .merge(sign_in::SignIn::routes())
        .merge(graph::ManageApi::routes(&state))
        .layer(DefaultBodyLimit::max(MAX_RELAY_BODY))
        .with_state(state)
}

/// Every box this edge routes, newest first by contact, and whether this
/// edge manages it.
async fn boxes(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let Some(manage) = st.manage.clone() else {
        return off();
    };
    if !manage.signed_in(&headers) {
        return unauthorized();
    }
    let ttl = st.opts.heartbeat_ttl();
    let snapshot = st.reg.export().await;
    let mut rows: Vec<_> = snapshot
        .tenants()
        .iter()
        .filter(|(_, t)| t.via().is_none())
        .map(|(id, t)| {
            serde_json::json!({
                "id": id,
                "hostname": t.hostname(),
                "seenAgoSecs": t.seen_ago_secs(),
                "managed": manage.is_managed(id, ttl),
            })
        })
        .collect();
    rows.sort_by_key(|r| r["seenAgoSecs"].as_u64().unwrap_or(u64::MAX));
    Json(serde_json::json!({ "boxes": rows })).into_response()
}

/// Read Traefik's counters every [`stats::SCRAPE_EVERY`] for as long as the
/// registrar runs. Spawned by `serve` when the page has a metrics URL.
async fn scrape_loop(manage: Arc<Manage>) {
    let Some(url) = manage.metrics.clone() else {
        return;
    };
    let mut tick = tokio::time::interval(stats::SCRAPE_EVERY);
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut warned = false;
    loop {
        tick.tick().await;
        let read = async {
            let resp = manage
                .http
                .get(&url)
                .timeout(SCRAPE_TIMEOUT)
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)?;
            resp.text().await
        }
        .await;
        let now = unix_now();
        let mut ring = manage
            .stats
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match read {
            Ok(text) => {
                ring.record(Reading::from_samples(&stats::parse(&text)), now);
                warned = false;
            }
            Err(e) => {
                if !warned {
                    tracing::warn!(target: Action::Serve.target(), "reading Traefik's metrics at {url}: {e}");
                    warned = true;
                }
                ring.failed(format!("Traefik's counters could not be read at {url}"));
            }
        }
    }
}

/// One read of Traefik's counters; they are a few kilobytes on loopback.
const SCRAPE_TIMEOUT: Duration = Duration::from_secs(5);

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// What Traefik counted: the Statistics page's document (`crate::stats`).
async fn statistics(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let Some(manage) = st.manage.clone() else {
        return off();
    };
    if !manage.signed_in(&headers) {
        return unauthorized();
    }
    if manage.metrics.is_none() {
        return Json(serde_json::json!({
            "available": false,
            "reason": "this edge does not read Traefik's counters",
            "since": null,
            "totals": {}, "codes": {}, "protocols": {},
            "perMinute": [], "routes": [],
        }))
        .into_response();
    }
    let hosts = st.discovery.hosts_by_service();
    let doc = manage
        .stats
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .document(&hosts, unix_now());
    Json(doc).into_response()
}

/// A path under the box's `/api/` this relay will ask for: plain segments
/// only, so the box's nginx and lososd see exactly the route the page named.
fn plain_route(rest: &str) -> bool {
    !rest.is_empty()
        && rest.len() <= 200
        && rest.split('/').all(|seg| {
            !seg.is_empty()
                && seg != "."
                && seg != ".."
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        })
}

/// A query string this relay passes on: the URL-safe characters a page's
/// search or filter needs, and nothing that could end the URL early.
fn plain_query(query: &str) -> bool {
    query.len() <= 512
        && query.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'-' | b'_'
                        | b'.'
                        | b'~'
                        | b'%'
                        | b'='
                        | b'&'
                        | b'+'
                        | b'!'
                        | b'*'
                        | b'('
                        | b')'
                        | b'\''
                )
        })
}

/// One call to a managed box's lososd, through the box's tunnel.
async fn relay(
    State(st): State<AppState>,
    UrlPath((id, rest)): UrlPath<(String, String)>,
    RawQuery(query): RawQuery,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(manage) = st.manage.clone() else {
        return off();
    };
    let Some(who) = manage.who(&headers) else {
        return unauthorized();
    };
    if !plain_route(&rest) || !query.as_deref().is_none_or(plain_query) {
        return plain(StatusCode::BAD_REQUEST, "not a route on the box");
    }
    let path = match query.filter(|query| !query.is_empty()) {
        Some(query) => format!("{rest}?{query}"),
        None => rest,
    };
    let kind = headers.get(header::CONTENT_TYPE);
    let asked = match ManagedBox::find(&st, &manage, &id).await {
        Ok(found) => found.ask(method, &path, kind, body, Some(&who)).await,
        Err(refused) => Err(refused),
    };
    asked.map_or_else(|refused| refused, Answer::into_response)
}

/// The box's own token, which it enrolled with and its lososd checks.
async fn box_token(st: &AppState, id: &str) -> Option<String> {
    let tenants = st.tenants.load(st.opts.tenants_file()).await.ok()?;
    let entry = lookup_tenant(st, &tenants, id).await.ok()??;
    let token = tokio::fs::read_to_string(&entry.token_file).await.ok()?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// Shared with [`super::build`], which keeps it in [`AppState`].
pub(super) type Shared = Option<Arc<Manage>>;

#[cfg(test)]
mod tests;
