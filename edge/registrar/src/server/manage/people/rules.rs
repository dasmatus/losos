//! The custom roles and the sign-in rules of every box, and the check of a
//! new password against them.

use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{delete, post};
use axum::{Json, Router};
use losos_gateway_core::admins::Admins;
use losos_gateway_core::roster::Roster;
use losos_password_rules_core::{PasswordRules, Setting};
use serde::Deserialize;

use super::super::staff::{Staff, System};
use super::super::{plain, unix_now, AppState, Manage};
use super::routes::PeopleRoutes;
use super::Crew;

/// The routes, and their bodies.
pub(super) struct RuleRoutes;

#[derive(Deserialize)]
struct Role {
    /// The role to change; none for a new one.
    id: Option<String>,
    name: String,
    #[serde(default)]
    sections: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignIn {
    two_factor: bool,
    password_days: u32,
}

#[derive(Deserialize)]
struct Passwords {
    /// The rules in their language; empty for none.
    script: String,
    /// A password that keeps every rule, checked and thrown away.
    #[serde(default)]
    example: String,
}

impl RuleRoutes {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/manage/api/roles", post(Self::put_role))
            .route("/manage/api/roles/{id}", delete(Self::remove_role))
            .route("/manage/api/rules", post(Self::sign_in))
            .route("/manage/api/password-rules", post(Self::passwords))
    }

    async fn put_role(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(role): Json<Role>,
    ) -> Response {
        let done = async {
            let (manage, who) = PeopleRoutes::caller(&st, &headers)?;
            let sections = Roster::sections(&manage.people.docs());
            let put = |roster: &mut Roster| {
                roster.put_role(role.id.as_deref(), &role.name, &role.sections, &sections)
            };
            let id = manage.people.change(&who, put).await?;
            let did = format!("saved the role {id}");
            Ok(PeopleRoutes::done(&st, &manage, &who, &did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn remove_role(
        State(st): State<AppState>,
        UrlPath(id): UrlPath<String>,
        headers: HeaderMap,
    ) -> Response {
        let done = async {
            let (manage, who) = PeopleRoutes::caller(&st, &headers)?;
            let gone = |roster: &mut Roster| roster.remove_role(&id);
            manage.people.change(&who, gone).await?;
            let did = format!("removed the role {id}");
            Ok(PeopleRoutes::done(&st, &manage, &who, &did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn sign_in(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(rules): Json<SignIn>,
    ) -> Response {
        let done = async {
            let (manage, who) = PeopleRoutes::caller(&st, &headers)?;
            let set = |roster: &mut Roster| roster.rules(rules.two_factor, rules.password_days);
            manage.people.change(&who, set).await?;
            let did = "changed the sign-in rules of every box";
            Ok(PeopleRoutes::done(&st, &manage, &who, did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }

    async fn passwords(
        State(st): State<AppState>,
        headers: HeaderMap,
        Json(asked): Json<Passwords>,
    ) -> Response {
        let done = async {
            let (manage, who) = PeopleRoutes::caller(&st, &headers)?;
            let rules = PasswordRules::new(asked.script);
            let setting = Setting::new("", unix_now());
            let names: Vec<String> = {
                let roster = manage.people.roster.lock().await;
                roster.set().people().keys().cloned().collect()
            };
            rules
                .validate(&asked.example, setting)
                .and_then(|()| {
                    rules.suit(&asked.example, setting, names.iter().map(String::as_str))
                })
                .map_err(|why| plain(StatusCode::BAD_REQUEST, &why))?;
            let script = rules.script().to_string();
            let set = |roster: &mut Roster| {
                *roster.set_mut().rules_mut().passwords_mut() = Some(script);
                Ok(())
            };
            manage.people.change(&who, set).await?;
            let did = "changed the password rules of every box";
            Ok(PeopleRoutes::done(&st, &manage, &who, did).await)
        };
        done.await.unwrap_or_else(|refused: Response| refused)
    }
}

impl Crew {
    /// The hash of a new password for `name`, held to the rules every
    /// password keeps and then to the gateway's own.
    pub(super) async fn hash(
        &self,
        manage: &Manage,
        name: &str,
        password: String,
    ) -> Result<String, Response> {
        let rules = self.roster.lock().await.set().rules().passwords().clone();
        PasswordRules::new(rules.unwrap_or_default())
            .keep(&password, Setting::new(name, unix_now()))
            .map_err(|why| plain(StatusCode::BAD_REQUEST, &why))?;
        let made = manage
            .staff
            .slow(move || Admins::hash(&password, &System))
            .await?;
        made.map_err(|refused| Staff::refused(&refused))
    }
}
