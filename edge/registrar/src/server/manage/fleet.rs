//! One set of settings for every box joined to this gateway. What its admins
//! decided is in `fleet.json` beside the manage key ([`Settings`]), and each
//! box is compared with it ([`Keeper`]), also one that was off or joins later.
//! An option nobody decided stays as the box has it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use miette::{Context, IntoDiagnostic, Result};
use serde_json::{json, Value};

use super::{off, plain, unauthorized, AppState, Manage, Who};
use crate::action::Action;
use crate::fsutil;

mod keeper;
mod settings;
pub(super) use keeper::Keeper;
use keeper::Seen;
use settings::{Change, Settings};

/// The settings, the file they are kept in, and what each box last said.
pub(super) struct Fleet {
    file: PathBuf,
    settings: tokio::sync::Mutex<Settings>,
    seen: Mutex<BTreeMap<String, Seen>>,
    /// Wakes the keeper when an admin changed something.
    changed: tokio::sync::Notify,
}

impl Fleet {
    /// Read the settings, or start with none when there is no file yet.
    ///
    /// # Errors
    /// The file cannot be read, or is not one this edge wrote.
    pub(super) fn load(file: &Path) -> Result<Self> {
        let settings = match std::fs::read(file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .into_diagnostic()
                .wrap_err_with(|| format!("read {}", file.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(error) => {
                return Err(error)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("read {}", file.display()))
            }
        };
        Ok(Self {
            file: file.to_path_buf(),
            settings: tokio::sync::Mutex::new(settings),
            seen: Mutex::new(BTreeMap::new()),
            changed: tokio::sync::Notify::new(),
        })
    }

    /// Only the registrar reads the file.
    fn mode() -> u32 {
        0o600
    }

    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/fleet", get(Self::show).post(Self::set))
            .route(
                "/manage/api/fleet/boxes/{id}",
                get(Self::show_box).post(Self::set_box),
            )
    }

    /// Send the keeper to the boxes now.
    pub(super) fn wake(&self) {
        self.changed.notify_one();
    }

    fn with_seen<T>(&self, read: impl FnOnce(&mut BTreeMap<String, Seen>) -> T) -> T {
        read(&mut self.seen.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn manage(st: &AppState, headers: &HeaderMap) -> Result<(Arc<Manage>, Who), Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        let who = manage.who(headers).ok_or_else(unauthorized)?;
        Ok((manage, who))
    }

    /// `GET /manage/api/fleet`: every option of the boxes with its shared
    /// value, and how far each box is.
    async fn show(State(st): State<AppState>, headers: HeaderMap) -> Response {
        match Self::manage(&st, &headers) {
            Ok((manage, _)) => Json(manage.fleet.document(&st, &manage).await).into_response(),
            Err(refused) => refused,
        }
    }

    async fn document(&self, st: &AppState, manage: &Manage) -> Value {
        let settings = self.settings.lock().await;
        let ttl = st.opts.heartbeat_ttl();
        self.with_seen(|seen| {
            let docs: Vec<&[Value]> = seen.values().map(Seen::options).collect();
            let boxes: Vec<Value> = seen
                .iter()
                .map(|(id, seen)| {
                    let mut row = seen.row(manage.is_managed(id, ttl));
                    row["id"] = json!(id);
                    row["own"] = json!(settings.has_own(id));
                    row
                })
                .collect();
            json!({ "options": settings.shared_rows(&docs), "boxes": boxes })
        })
    }

    /// `GET /manage/api/fleet/boxes/{id}`: the options as this box has them.
    async fn show_box(
        State(st): State<AppState>,
        UrlPath(id): UrlPath<String>,
        headers: HeaderMap,
    ) -> Response {
        match Self::manage(&st, &headers) {
            Ok((manage, _)) => manage.fleet.box_document(&id).await,
            Err(refused) => refused,
        }
    }

    async fn box_document(&self, id: &str) -> Response {
        let settings = self.settings.lock().await;
        let rows = self.with_seen(|seen| {
            seen.get(id)
                .map(|seen| settings.own_rows(id, seen.options()))
        });
        match rows {
            Some(rows) => Json(json!({ "options": rows })).into_response(),
            None => plain(StatusCode::NOT_FOUND, "that box has not answered yet"),
        }
    }

    /// `POST /manage/api/fleet`: change the shared settings.
    async fn set(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(change): Json<Change>,
    ) -> Response {
        match Self::manage(&st, &headers) {
            Ok((manage, who)) => match manage.fleet.take(None, change, &who).await {
                Ok(()) => Json(manage.fleet.document(&st, &manage).await).into_response(),
                Err(refused) => refused,
            },
            Err(refused) => refused,
        }
    }

    /// `POST /manage/api/fleet/boxes/{id}`: change one box's own values.
    async fn set_box(
        State(st): State<AppState>,
        UrlPath(id): UrlPath<String>,
        headers: HeaderMap,
        Json(change): Json<Change>,
    ) -> Response {
        match Self::manage(&st, &headers) {
            Ok((manage, who)) => match manage.fleet.take(Some(&id), change, &who).await {
                Ok(()) => manage.fleet.box_document(&id).await,
                Err(refused) => refused,
            },
            Err(refused) => refused,
        }
    }

    /// Check a change, write it down, and send the keeper out with it.
    async fn take(&self, only: Option<&str>, change: Change, who: &Who) -> Result<(), Response> {
        let known = self.with_seen(|seen| {
            if let Some(id) = only {
                return seen.get(id).map(|seen| seen.options().to_vec());
            }
            let docs: Vec<&[Value]> = seen.values().map(Seen::options).collect();
            Some(Settings::union(&docs))
        });
        let known =
            known.ok_or_else(|| plain(StatusCode::NOT_FOUND, "that box has not answered yet"))?;
        let mut settings = self.settings.lock().await;
        let mut next = settings.clone();
        next.change(only, change, &known, who.name())
            .map_err(|why| plain(StatusCode::BAD_REQUEST, &why))?;
        let text = serde_json::to_vec_pretty(&next).unwrap_or_default();
        if let Err(error) = fsutil::atomic_write(&self.file, &text, Self::mode()).await {
            tracing::error!(target: Action::Serve.target(), "{}: {error}", self.file.display());
            return Err(plain(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the settings could not be written down",
            ));
        }
        *settings = next;
        self.changed.notify_one();
        Ok(())
    }
}
