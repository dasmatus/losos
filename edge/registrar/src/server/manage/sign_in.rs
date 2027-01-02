//! An admin's way in: `POST /manage/api/sign-in` takes the name and the
//! password, `…/code` the code, and answers with a session's token, which the
//! page sends as it would the manage key. Nobody is signed in yet here, so
//! none of it is GraphQL.

use std::future::{ready, Ready};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use losos_gateway_core::admins::Admins;
use serde::Deserialize;
use serde_json::json;

use super::staff::{Staff, System};
use super::through_box::ThroughBox;
use super::{off, unix_now, AppState};
use crate::action::Action;

/// The routes, and their bodies.
pub(super) struct SignIn;

#[derive(Deserialize)]
struct Password {
    name: String,
    password: String,
}

#[derive(Deserialize)]
struct Code {
    ticket: String,
    code: String,
}

impl SignIn {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/sign-in", get(Self::form).post(Self::password))
            .route("/manage/api/sign-in/code", post(Self::code))
            .route("/manage/api/session", delete(Self::leave))
            .merge(ThroughBox::routes())
    }

    /// `GET`: whether there are admins to sign in as, and whether the first
    /// one is still to be made (`super::setup`), and the boxes one of them
    /// can sign in through (`super::through_box`).
    async fn form(State(st): State<AppState>) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        let admins = manage.staff.admins().lock().await;
        let boxes = ThroughBox::rows(&st, &manage, admins.homes().into_iter());
        let named = !admins.is_empty();
        drop(admins);
        let setup = manage.staff.first().waits();
        Json(json!({ "named": named, "setup": setup, "boxes": boxes })).into_response()
    }

    async fn password(State(st): State<AppState>, Json(asked): Json<Password>) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        Self::check(&manage.staff, asked)
            .await
            .unwrap_or_else(|refused| refused)
    }

    async fn check(staff: &Staff, asked: Password) -> Result<Response, Response> {
        let Password { name, password } = asked;
        let may = staff.door().may_try(&name, unix_now());
        may.map_err(|refused| Staff::refused(&refused))?;
        let admins = staff.admins().lock().await;
        let hash = admins.hash_of(&name).map(str::to_string);
        drop(admins);
        let tried = hash.clone();
        let right = staff
            .slow(move || Admins::matches(tried.as_deref(), &password))
            .await?;
        let admins = staff.admins().lock().await;
        // The password may have changed while it was checked.
        if !right || admins.hash_of(&name) != hash.as_deref() {
            tracing::warn!(target: Action::Serve.target(), "manage: a wrong sign-in");
            return Err(Staff::refused(&staff.door().refuse(&name, unix_now())));
        }
        let next = staff
            .door()
            .password_was_right(&admins, &name, unix_now(), &System)
            .map_err(|refused| Staff::refused(&refused))?;
        Ok(Json(next.document(&Self::host().await)).into_response())
    }

    /// What an authenticator app lists the gateway under.
    pub(super) async fn host() -> String {
        let name = tokio::fs::read_to_string("/proc/sys/kernel/hostname").await;
        name.map_or_default(|name| name.trim().to_string())
    }

    async fn code(State(st): State<AppState>, Json(asked): Json<Code>) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        let staff = &manage.staff;
        let Code { ticket, code } = asked;
        let opened = staff
            .change(|admins| {
                staff
                    .door()
                    .code(admins, &ticket, &code, unix_now(), &System)
            })
            .await;
        match opened {
            Ok((name, token)) => {
                tracing::info!(target: Action::Serve.target(), "manage: {name} signed in");
                Json(json!({ "name": name, "token": token.expose() })).into_response()
            }
            Err(refused) => refused,
        }
    }

    /// `DELETE /manage/api/session`: sign out.
    fn leave((State(st), headers): (State<AppState>, HeaderMap)) -> Ready<Response> {
        let Some(manage) = st.manage.clone() else {
            return ready(off());
        };
        if let Some(token) = Staff::bearer(&headers) {
            manage.staff.door().leave(token);
        }
        ready(StatusCode::NO_CONTENT.into_response())
    }
}
