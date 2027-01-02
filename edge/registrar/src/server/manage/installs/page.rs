//! The New PCs page's routes.

use std::sync::Arc;

use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use losos_gateway_core::installs::{Mac, Pcs};
use serde::Deserialize;

use super::{off, plain, unauthorized, unix_now, Action, AppState, Manage, Who};

/// The routes, and their bodies.
pub(in crate::server::manage) struct NewPcs;

#[derive(Deserialize)]
struct Switch {
    open: bool,
}

#[derive(Deserialize)]
struct Accept {
    from: String,
}

impl NewPcs {
    pub(in crate::server::manage) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/netboot", get(Self::list).post(Self::switch))
            .route(
                "/manage/api/netboot/pcs/{mac}",
                post(Self::accept).delete(Self::forget),
            )
            .route("/manage/api/netboot/pcs/{mac}/decline", post(Self::decline))
    }

    fn caller(st: &AppState, headers: &HeaderMap) -> Result<(Arc<Manage>, Who), Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        let who = manage.who(headers).ok_or_else(unauthorized)?;
        Ok((manage, who))
    }

    async fn list(State(st): State<AppState>, headers: HeaderMap) -> Response {
        match Self::caller(&st, &headers) {
            Ok((manage, _)) => Json(manage.installs.document().await).into_response(),
            Err(refused) => refused,
        }
    }

    async fn switch(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(to): Json<Switch>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let installs = &manage.installs;
            if installs.marker.is_none() {
                return Err(plain(
                    StatusCode::CONFLICT,
                    "this edge does not install PCs over the network",
                ));
            }
            let set = |pcs: &mut Pcs| {
                pcs.set_open(to.open);
                Ok(())
            };
            installs.change(set).await?;
            installs.mark(to.open);
            installs.changed.notify_one();
            let word = if to.open { "on" } else { "off" };
            Self::log(&who, &format!("turned network installs {word}"));
            Ok(Json(installs.document().await).into_response())
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn accept(
        State(st): State<AppState>,
        UrlPath(mac): UrlPath<String>,
        headers: HeaderMap,
        Json(new): Json<Accept>,
    ) -> Response {
        let from = new.from;
        let word = format!("accepted, from {from}");
        Self::decide(&st, &headers, &mac, &word, |manage, pcs, mac| {
            pcs.accept(mac, &from, &manage.installs.offers(), unix_now())
        })
        .await
    }

    async fn decline(
        State(st): State<AppState>,
        UrlPath(mac): UrlPath<String>,
        headers: HeaderMap,
    ) -> Response {
        Self::decide(&st, &headers, &mac, "declined", |_, pcs, mac| {
            pcs.decline(mac)
        })
        .await
    }

    async fn forget(
        State(st): State<AppState>,
        UrlPath(mac): UrlPath<String>,
        headers: HeaderMap,
    ) -> Response {
        Self::decide(&st, &headers, &mac, "forgotten", |_, pcs, mac| {
            pcs.forget(mac)
        })
        .await
    }

    async fn decide(
        st: &AppState,
        headers: &HeaderMap,
        mac: &str,
        word: &str,
        decision: impl FnOnce(&Manage, &mut Pcs, &Mac) -> Result<(), &'static str>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(st, headers)?;
            let mac = Mac::read(mac)
                .ok_or_else(|| plain(StatusCode::BAD_REQUEST, "not a network address of a PC"))?;
            let change = |pcs: &mut Pcs| decision(&manage, pcs, &mac);
            manage.installs.change(change).await?;
            Self::log(&who, &format!("the PC {mac} is {word}"));
            Ok(Json(manage.installs.document().await).into_response())
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    fn log(who: &Who, did: &str) {
        let who = who.name();
        tracing::info!(target: Action::Serve.target(), "manage: {who}: {did}");
    }
}
