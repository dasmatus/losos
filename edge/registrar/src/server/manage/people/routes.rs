//! What an admin does to the people of the boxes. Each change answers with
//! the page's whole document.

use std::sync::Arc;

use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use losos_gateway_core::refusal::Refusal;
use losos_gateway_core::roster::{NewPerson, Roster};
use serde::Deserialize;

use super::super::{off, plain, unauthorized, unix_now, AppState, Manage, ManagedBox, Who};
use super::rules::RuleRoutes;
use super::Crew;
use crate::action::Action;

/// The routes, and their bodies.
pub(in crate::server::manage) struct PeopleRoutes;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Added {
    name: String,
    #[serde(default)]
    display_name: String,
    password: String,
    #[serde(default)]
    groups: Vec<String>,
}

/// What to change about a person; a field left out stays.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Changed {
    groups: Option<Vec<String>>,
    password: Option<String>,
    suspended: Option<bool>,
    /// They set up their authenticator app and passkeys again.
    #[serde(default)]
    forget_factors: bool,
}

#[derive(Deserialize)]
struct Adopted {
    #[serde(rename = "box")]
    id: String,
}

impl PeopleRoutes {
    pub(in crate::server::manage) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/people", get(Self::list).post(Self::add))
            .route(
                "/manage/api/people/{name}",
                delete(Self::remove).post(Self::edit),
            )
            .route("/manage/api/people/{name}/adopt", post(Self::adopt))
            .merge(RuleRoutes::routes())
    }

    pub(super) fn caller(
        st: &AppState,
        headers: &HeaderMap,
    ) -> Result<(Arc<Manage>, Who), Response> {
        let manage = st.manage.clone().ok_or_else(off)?;
        let who = manage.who(headers).ok_or_else(unauthorized)?;
        Ok((manage, who))
    }

    /// Note what was done, send the keeper out with it, and answer.
    pub(super) async fn done(st: &AppState, manage: &Manage, who: &Who, did: &str) -> Response {
        let who = who.name();
        tracing::info!(target: Action::Serve.target(), "manage: {who} {did}");
        manage.fleet.wake();
        Json(manage.people.document(st, manage).await).into_response()
    }

    async fn list(State(st): State<AppState>, headers: HeaderMap) -> Response {
        match Self::caller(&st, &headers) {
            Ok((manage, _)) => Json(manage.people.document(&st, &manage).await).into_response(),
            Err(refused) => refused,
        }
    }

    async fn add(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(new): Json<Added>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let crew = &manage.people;
            let hash = crew.hash(&manage, &new.name, new.password).await?;
            let sections = Roster::sections(&crew.docs());
            let person = NewPerson::build()
                .name(&new.name)
                .display_name(&new.display_name)
                .groups(&new.groups)
                .hash(hash)
                .at(unix_now())
                .done();
            crew.change(&who, |roster| roster.add(person, &sections))
                .await?;
            let did = format!("added {} to every box", new.name);
            Ok(Self::done(&st, &manage, &who, &did).await)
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
            let crew = &manage.people;
            crew.change(&who, |roster| roster.remove(&name)).await?;
            let did = format!("removed {name} from every box");
            Ok(Self::done(&st, &manage, &who, &did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn edit(
        State(st): State<AppState>,
        UrlPath(name): UrlPath<String>,
        headers: HeaderMap,
        Json(new): Json<Changed>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let crew = &manage.people;
            let hash = match new.password {
                Some(password) => Some(crew.hash(&manage, &name, password).await?),
                None => None,
            };
            let sections = Roster::sections(&crew.docs());
            let now = unix_now();
            let changed = |roster: &mut Roster| {
                if let Some(groups) = &new.groups {
                    roster.access(&name, groups, &sections)?;
                }
                if let Some(hash) = hash {
                    roster.password(&name, hash, now)?;
                }
                if let Some(suspended) = new.suspended {
                    roster.suspend(&name, suspended)?;
                }
                if new.forget_factors {
                    roster.reset_factors(&name, now)?;
                }
                Ok::<(), Refusal>(())
            };
            crew.change(&who, changed).await?;
            let did = format!("changed the account of {name} on every box");
            Ok(Self::done(&st, &manage, &who, &did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    /// Put an account that one box has on every box, with its password.
    async fn adopt(
        State(st): State<AppState>,
        UrlPath(name): UrlPath<String>,
        headers: HeaderMap,
        Json(from): Json<Adopted>,
    ) -> Response {
        let done = async {
            let (manage, who) = Self::caller(&st, &headers)?;
            let crew = &manage.people;
            let docs = crew.docs();
            let unknown = || plain(StatusCode::NOT_FOUND, "that box has no such account");
            let people = docs.get(&from.id).and_then(|doc| doc["people"].as_array());
            let held = people.and_then(|people| people.iter().find(|held| held["name"] == *name));
            let held = held.ok_or_else(unknown)?;
            let found = ManagedBox::find(&st, &manage, &from.id).await?;
            let kept = Crew::password(&found, &name).await;
            let (hash, at) = kept.ok_or_else(unknown)?;
            let groups = Roster::portable(held);
            let person = NewPerson::build()
                .name(&name)
                .display_name(held["displayName"].as_str().unwrap_or_default())
                .groups(&groups)
                .hash(hash)
                .at(at)
                .done();
            let sections = Roster::sections(&docs);
            crew.change(&who, |roster| roster.add(person, &sections))
                .await?;
            let did = format!("put {name} of {} on every box", from.id);
            Ok(Self::done(&st, &manage, &who, &did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }
}
