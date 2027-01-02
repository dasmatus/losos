//! The first-time setup, while the gateway has no admin: `…/setup/code`
//! checks the code on its screen, and `/manage/api/setup` makes the first
//! admin with it. The answer goes on as a sign-in does, with the app to set
//! up, and gives the manage key out once, for the admin to keep.

use std::future::{ready, Ready};
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use losos_gateway_core::admins::Admins;
use serde::Deserialize;
use serde_json::json;

use super::sign_in::SignIn;
use super::staff::{Staff, System};
use super::{off, unix_now, AppState, Manage};
use crate::action::Action;

/// The routes, and their bodies.
pub(super) struct Setup;

#[derive(Deserialize)]
struct Typed {
    code: String,
}

#[derive(Deserialize)]
struct First {
    code: String,
    name: String,
    password: String,
}

impl Setup {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/setup/code", post(Self::code))
            .route("/manage/api/setup", post(Self::admin))
    }

    fn allowed(st: &AppState, code: &str) -> Result<Arc<Manage>, Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        manage.staff.first().check(code).map_err(|refused| {
            tracing::warn!(target: Action::Serve.target(), "manage: setup refused: {refused}");
            Staff::refused(&refused)
        })?;
        Ok(manage)
    }

    fn code(State(st): State<AppState>, Json(typed): Json<Typed>) -> Ready<Response> {
        ready(match Self::allowed(&st, &typed.code) {
            Ok(_) => StatusCode::NO_CONTENT.into_response(),
            Err(refused) => refused,
        })
    }

    async fn admin(State(st): State<AppState>, Json(first): Json<First>) -> Response {
        Self::make(&st, first)
            .await
            .unwrap_or_else(|refused| refused)
    }

    async fn make(st: &AppState, first: First) -> Result<Response, Response> {
        let First {
            code,
            name,
            password,
        } = first;
        let manage = Self::allowed(st, &code)?;
        let staff = &manage.staff;
        let hash = staff
            .slow(move || Admins::hash(&password, &System))
            .await?
            .map_err(|refused| Staff::refused(&refused))?;
        // Someone else with the code may have been faster: `found` decides.
        staff
            .change(|admins| admins.found(&name, hash, unix_now()))
            .await?;
        tracing::info!(target: Action::Serve.target(), "manage: {name} set this gateway up");
        let admins = staff.admins().lock().await;
        let next = staff
            .door()
            .password_was_right(&admins, &name, unix_now(), &System)
            .map_err(|refused| Staff::refused(&refused))?;
        drop(admins);
        let mut said = next.document(&SignIn::host().await);
        said["key"] = json!(manage.key);
        Ok(Json(said).into_response())
    }
}
