//! Signing in through a box: an admin links their account on one of the
//! managed boxes, and its LosOS Login, which has their passkey, then vouches
//! for them (`losos_sign_in_core::approval`). The gateway's own page is http,
//! where no passkey works. The box sends the person back to this page, which
//! hands the approval in at `…/sign-in/box/approval`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use losos_gateway_core::asks::Purpose;
use losos_sign_in_core::approval::Approval;
use losos_sign_in_core::token::Token;
use serde::Deserialize;
use serde_json::{json, Value};

use super::admins::AdminRoutes;
use super::staff::{Staff, System, Who};
use super::{off, plain, unauthorized, unix_now, AppState, Manage};
use crate::action::Action;
use crate::sign_in::Home;

/// The routes, and their bodies.
pub(super) struct ThroughBox;

#[derive(Deserialize)]
struct Chosen {
    /// The box's id on this gateway.
    id: String,
}

/// What a box answered, as its page passed it on.
#[derive(Deserialize)]
struct Answer {
    ask: String,
    account: String,
    approval: String,
}

impl ThroughBox {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/sign-in/box", post(Self::sign_in))
            .route("/manage/api/sign-in/box/approval", post(Self::approval))
            .route("/manage/api/me/box", post(Self::link).delete(Self::unlink))
    }

    /// A box that can vouch for someone now: it is managed from here and its
    /// heartbeats say what it is called on this network.
    fn home(st: &AppState, manage: &Manage, id: &str) -> Option<Home> {
        let managed = manage.is_managed(id, st.opts.heartbeat_ttl());
        managed.then(|| st.sign_in.as_ref()?.home(id)).flatten()
    }

    /// Those of `ids` that can vouch now, for the page.
    pub(super) fn rows<'a>(
        st: &AppState,
        manage: &Manage,
        ids: impl Iterator<Item = &'a str>,
    ) -> Vec<Value> {
        ids.filter_map(|id| {
            let home = Self::home(st, manage, id)?;
            Some(json!({ "id": id, "name": home.lan() }))
        })
        .collect()
    }

    /// Where the person goes to confirm.
    fn begin(
        st: &AppState,
        manage: &Manage,
        purpose: Purpose,
        id: String,
    ) -> Result<Response, Response> {
        let home = Self::home(st, manage, &id)
            .ok_or_else(|| plain(StatusCode::CONFLICT, "that box does not answer now"))?;
        let ask = manage
            .staff
            .asks()
            .begin(purpose, id, unix_now(), &System)
            .map_err(|refused| Staff::refused(&refused))?;
        let url = format!("https://{}.local/gateway#{}", home.lan(), ask.expose());
        Ok(Json(json!({ "url": url })).into_response())
    }

    async fn sign_in(State(st): State<AppState>, Json(chosen): Json<Chosen>) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        let linked = manage.staff.admins().lock().await;
        if !linked.homes().contains(&chosen.id.as_str()) {
            return plain(StatusCode::NOT_FOUND, "no admin signs in through that box");
        }
        drop(linked);
        Self::begin(&st, &manage, Purpose::SignIn, chosen.id).unwrap_or_else(|refused| refused)
    }

    /// The signed-in admin behind `headers`. The manage key is nobody's
    /// account, so it links none.
    fn admin(st: &AppState, headers: &HeaderMap) -> Result<(Arc<Manage>, String), Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        match manage.who(headers).ok_or_else(unauthorized)? {
            Who::Admin(name) => Ok((manage, name)),
            Who::Key => Err(plain(
                StatusCode::CONFLICT,
                "sign in with your name to link a box",
            )),
        }
    }

    async fn link(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(chosen): Json<Chosen>,
    ) -> Response {
        std::future::ready(Self::admin(&st, &headers))
            .await
            .and_then(|(manage, name)| Self::begin(&st, &manage, Purpose::Link(name), chosen.id))
            .unwrap_or_else(|refused| refused)
    }

    async fn unlink(State(st): State<AppState>, headers: HeaderMap) -> Response {
        let done = async {
            let (manage, name) = Self::admin(&st, &headers)?;
            manage.staff.change(|admins| admins.unlink(&name)).await?;
            AdminRoutes::log(&Who::Admin(name.clone()), "unlinked the box of", &name);
            Ok(AdminRoutes::document(&st, &manage, &Who::Admin(name)).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn approval(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(answer): Json<Answer>,
    ) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        Self::take(&st, &manage, &headers, answer)
            .await
            .unwrap_or_else(|refused| refused)
    }

    async fn take(
        st: &AppState,
        manage: &Manage,
        headers: &HeaderMap,
        answer: Answer,
    ) -> Result<Response, Response> {
        let late = || plain(StatusCode::FORBIDDEN, "too much time passed; start again");
        let ask = Token::parse(&answer.ask).ok_or_else(late)?;
        let taken = manage.staff.asks().take(&ask, unix_now());
        let (purpose, id) = taken.ok_or_else(late)?;
        let home = Self::home(st, manage, &id).ok_or_else(late)?;
        if !Approval::holds(home.secret(), &ask, &answer.account, &answer.approval) {
            tracing::warn!(target: Action::Serve.target(), "manage: a wrong approval from {id}");
            return Err(plain(StatusCode::FORBIDDEN, "the box did not approve this"));
        }
        match purpose {
            Purpose::SignIn => Self::enter(manage, &id, &answer.account, home.secret()).await,
            Purpose::Link(name) => {
                // The one who asked has to be the one who comes back.
                if manage.who(headers) != Some(Who::Admin(name.clone())) {
                    return Err(unauthorized());
                }
                let linked = |admins: &mut losos_gateway_core::admins::Admins| {
                    admins.link(&name, &id, &answer.account, home.secret())
                };
                manage.staff.change(linked).await?;
                AdminRoutes::log(&Who::Admin(name.clone()), "linked a box to", &name);
                Ok(Json(json!({ "linked": home.lan() })).into_response())
            }
        }
    }

    async fn enter(
        manage: &Manage,
        id: &str,
        account: &str,
        secret: &str,
    ) -> Result<Response, Response> {
        let admins = manage.staff.admins().lock().await;
        let name = admins.at_home(id, account, secret).map(str::to_string);
        drop(admins);
        let name = name.ok_or_else(|| {
            plain(
                StatusCode::FORBIDDEN,
                "that account is not an admin of this gateway",
            )
        })?;
        let opened = manage.staff.door().begin(name, unix_now(), &System);
        let (name, token) = opened.map_err(|refused| Staff::refused(&refused))?;
        tracing::info!(target: Action::Serve.target(), "manage: {name} signed in through {id}");
        Ok(Json(json!({ "name": name, "token": token.expose() })).into_response())
    }
}
