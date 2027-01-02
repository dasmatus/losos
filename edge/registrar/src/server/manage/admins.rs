//! The gateway's admins, as the page lists and changes them. Every admin may
//! change the others: there is one kind.

use std::sync::Arc;

use axum::extract::{Path as UrlPath, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use losos_gateway_core::admins::Admins;
use serde::Deserialize;
use serde_json::json;

use super::staff::{Staff, System, Who};
use super::through_box::ThroughBox;
use super::{off, unauthorized, unix_now, AppState, Manage};
use crate::action::Action;

/// The routes, and their bodies.
pub(super) struct AdminRoutes;

#[derive(Deserialize)]
struct NewAdmin {
    name: String,
    password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewPassword {
    password: String,
    /// They set an authenticator app up again.
    #[serde(default)]
    forget_app: bool,
}

impl AdminRoutes {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/admins", get(Self::list).post(Self::add))
            .route("/manage/api/admins/{name}", delete(Self::remove))
            .route("/manage/api/admins/{name}/password", post(Self::renew))
    }

    fn caller(st: &AppState, headers: &HeaderMap) -> Result<(Arc<Manage>, Who), Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        let who = manage.who(headers).ok_or_else(unauthorized)?;
        Ok((manage, who))
    }

    /// Everyone, who asks, and the boxes an account can be linked on.
    pub(super) async fn document(st: &AppState, manage: &Manage, who: &Who) -> Response {
        let rows = manage.staff.admins().lock().await.rows();
        let you = match who {
            Who::Key => None,
            Who::Admin(name) => Some(name),
        };
        let live = manage.managed_now(st.opts.heartbeat_ttl());
        let boxes = ThroughBox::rows(st, manage, live.iter().map(String::as_str));
        Json(json!({ "you": you, "admins": rows, "boxes": boxes })).into_response()
    }

    async fn list(State(st): State<AppState>, headers: HeaderMap) -> Response {
        match Self::caller(&st, &headers) {
            Ok((manage, who)) => Self::document(&st, &manage, &who).await,
            Err(refused) => refused,
        }
    }

    async fn hash(staff: &Staff, password: String) -> Result<String, Response> {
        let made = staff.slow(move || Admins::hash(&password, &System)).await?;
        made.map_err(|refused| Staff::refused(&refused))
    }

    async fn add(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(new): Json<NewAdmin>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let hash = Self::hash(&manage.staff, new.password).await?;
            let added = |admins: &mut Admins| admins.add(&new.name, hash, who.name(), unix_now());
            manage.staff.change(added).await?;
            Self::log(&who, "added", &new.name);
            Ok(Self::document(&st, &manage, &who).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn remove(
        State(st): State<AppState>,
        UrlPath(name): UrlPath<String>,
        headers: HeaderMap,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            manage.staff.change(|admins| admins.remove(&name)).await?;
            manage.staff.door().turn_out(&name);
            Self::log(&who, "removed", &name);
            Ok(Self::document(&st, &manage, &who).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn renew(
        State(st): State<AppState>,
        UrlPath(name): UrlPath<String>,
        headers: HeaderMap,
        Json(new): Json<NewPassword>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let hash = Self::hash(&manage.staff, new.password).await?;
            let renewed = |admins: &mut Admins| admins.renew(&name, hash, new.forget_app);
            manage.staff.change(renewed).await?;
            manage.staff.door().turn_out(&name);
            Self::log(&who, "gave a new password to", &name);
            Ok(Self::document(&st, &manage, &who).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    pub(super) fn log(who: &Who, did: &str, name: &str) {
        let who = who.name();
        tracing::info!(target: Action::Serve.target(), "manage: {who} {did} the admin {name}");
    }
}
