//! The people and the sign-in rules the edge gateway keeps on this box. Only
//! the gateway asks here, through the box's own tunnel (`sections.json`'s
//! section `edge`): it reads who is on the box, and sends the whole set.

use std::collections::BTreeSet;

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_people_core::document::TakenOver;
use losos_people_core::shared::SharedPeople;
use losos_people_core::shared_take::Taken;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::people::groups::Groups;
use crate::http::people::remove::PeopleRemoval;
use crate::http::reply::Reply;
use crate::http::{Api, Principal};
use crate::login::Rules;
use crate::password_rules::PasswordRules;

mod here;
#[cfg(test)]
mod tests;
use here::Here;

/// The gateway's routes.
pub(in crate::http) struct SharedPeopleRoutes;

/// What `POST /api/people/managed` takes.
#[derive(Deserialize)]
struct Sent {
    /// The gateway's name for this set. The box answers with it later, so
    /// the gateway knows what it has.
    digest: String,
    set: SharedPeople,
}

impl SharedPeopleRoutes {
    pub(in crate::http) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/people/managed", web::get().to(Self::read))
            .route("/api/people/managed", web::post().to(Self::take))
            .route("/api/people/managed/{name}", web::get().to(Self::password));
    }

    /// The gateway's own turn. The spare key passes every section, and has
    /// no business here either.
    fn from_edge(who: &Principal, answer: impl FnOnce() -> anyhow::Result<Value>) -> HttpResponse {
        if !matches!(who, Principal::Edge) {
            let why = "only the edge gateway this box joined asks for this";
            return Reply::err(StatusCode::FORBIDDEN, why);
        }
        match answer() {
            Ok(document) => HttpResponse::Ok().json(document),
            Err(why) => Reply::error_response(&why),
        }
    }

    /// `GET /api/people/managed`: who is on this box, with no password hash,
    /// and which set of the gateway it has.
    async fn read(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people/managed", false, |who| {
            Self::from_edge(who, || Self::document(&api))
        })
        .await
    }

    fn document(api: &Api) -> anyhow::Result<Value> {
        let (rules, now) = (api.login.rules(), crate::login::now());
        let from: BTreeSet<String> = api.people.shared_names()?.into_iter().collect();
        let row = |person: crate::people::Listed| {
            let name = person.name();
            let (factors, _, held) = LoginMarks::login_standing(api, name, rules, now);
            json!({
                "name": name,
                "displayName": person.display_name(),
                "groups": person.groups(),
                "disabled": person.disabled(),
                "shared": from.contains(name),
                "passwordAt": api.login.password_at(name),
                "twoFactor": factors.any(),
                "locked": held,
            })
        };
        Ok(json!({
            "standalone": api.people.headers(),
            "digest": api.people.taken_over()?.map(|from| from.digest().clone()),
            "sections": crate::sections::names(),
            "roles": Groups::presets_json(&api.roles.all()),
            "rules": rules,
            "passwordRules": api.login.password_rules().script(),
            "people": api.people.list()?.into_iter().map(row).collect::<Vec<_>>(),
        }))
    }

    /// `GET /api/people/managed/{name}`: the hash of a password this person
    /// set here, so that their other boxes take it too.
    async fn password(
        api: web::Data<Api>,
        req: HttpRequest,
        name: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people/managed/{name}", true, |who| {
            Self::from_edge(who, || {
                let found = api.people.with_hash(&name)?;
                let unknown = || crate::people::Refused::Unknown(name.to_string());
                let (person, hash) = found.ok_or_else(unknown)?;
                let at = api.login.password_at(person.name());
                Ok(json!({ "password": hash, "passwordAt": at }))
            })
        })
        .await
    }

    /// `POST /api/people/managed`: take the gateway's set over.
    async fn take(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/people/managed", true, |who| {
            Self::from_edge(who, || {
                let sent: Sent = serde_json::from_slice(&body)?;
                Self::apply(&api, &sent)
            })
        })
        .await
    }

    fn apply(api: &Api, sent: &Sent) -> anyhow::Result<Value> {
        let gateway = api.backend.managed_by().unwrap_or_default();
        let before = api.people.taken_over()?;
        let before = before.filter(|from| *from.gateway() == gateway);
        let before = before.map_or_else(Vec::new, |from| from.roles().clone());
        // The roles first: the accounts below name them.
        api.roles.take_shared(&before, sent.set.roles())?;
        Self::rules(api, &sent.set)?;
        let roles = sent.set.roles().roles().keys().cloned().collect();
        let from = TakenOver::new(gateway, sent.digest.clone(), roles);
        let here = Here::new(api);
        let taken = api
            .people
            .take_shared(from, &sent.set, &here, |taken| Self::sign_in(api, taken))?;
        for name in taken.removed() {
            PeopleRemoval::forget(api, name);
        }
        LoginMarks::reconcile_login(api);
        Ok(json!({ "digest": sent.digest, "removed": taken.removed() }))
    }

    /// What LosOS Login keeps beside the people file.
    fn sign_in(api: &Api, taken: &Taken) -> anyhow::Result<()> {
        for (name, at) in taken.passwords() {
            api.login.record_password(name, *at)?;
        }
        for name in taken.factors() {
            api.login.reset_factors(name)?;
        }
        Ok(())
    }

    /// The rules the gateway decided; this box keeps the others.
    fn rules(api: &Api, set: &SharedPeople) -> anyhow::Result<()> {
        let (own, shared) = (api.login.rules(), set.rules());
        let next = Rules::new(
            shared.two_factor().unwrap_or(own.two_factor()),
            shared.password_days().unwrap_or(own.password_days()),
        );
        if next != own {
            api.login.set_rules(next)?;
        }
        if let Some(script) = shared.passwords() {
            api.login
                .set_password_rules(&PasswordRules::new(script.clone()))?;
        }
        Ok(())
    }

    /// Once the box left its gateway, the accounts it had from it are its
    /// own, for its administrators to change.
    pub(in crate::http) fn release(api: &Api) {
        let gateway = api.backend.managed_by().unwrap_or_default();
        if let Err(why) = api.people.release_unless(&gateway) {
            tracing::warn!(error = ?why, "the gateway's accounts could not become this box's own");
        }
    }
}
