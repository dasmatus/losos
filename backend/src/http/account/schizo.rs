//! Schizo mode, set by the owner.

use crate::http::guard::Guard;
use crate::http::guesses::Guesses;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Schizo mode, set by the owner.
pub(in crate::http) struct SchizoRoutes;

impl SchizoRoutes {
    /// The owner, when `who` is them signed in. Schizo mode is the owner's own
    /// setting: not an administrator's, not the spare key's.
    fn owner_of<'a>(api: &Api, who: &'a Principal) -> Option<&'a crate::people::Person> {
        use crate::losos::Losos;
        let person = who.person()?;
        let owner = api
            .backend
            .serialized(Losos::load_state)
            .ok()?
            .into_owner()?;
        (*person.name() == owner && person.groups().iter().any(|g| g == crate::people::OWNER))
            .then_some(person)
    }

    /// `GET /api/schizo`: whether schizo mode is on, and the computers it
    /// reaches, for the owner.
    pub(in crate::http) async fn get_schizo(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/schizo", false, |who| {
            if Self::owner_of(&api, who).is_none() {
                return Reply::err(StatusCode::FORBIDDEN, "schizo mode is the owner's to see");
            }
            match api.schizo.status() {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    /// `POST /api/schizo`: `{"on", "full", "duress"?}`, the owner signed in.
    /// Turning it on closes the box's open market listings.
    pub(in crate::http) async fn post_schizo(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape = r#"body must be JSON: {"on": bool, "full": bool, "duress"?: "..."}"#;
        Guard::guarded_as(&api, &req, "/api/schizo", true, |who| {
            let Some(owner) = Self::owner_of(&api, who) else {
                return Reply::err(
                    StatusCode::FORBIDDEN,
                    "only the owner turns schizo mode on or off",
                );
            };
            let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&body) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let (Some(on), full) = (
                doc.get("on").and_then(serde_json::Value::as_bool),
                doc.get("full")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
            ) else {
                return Reply::err(StatusCode::BAD_REQUEST, shape);
            };
            let duress = match doc.get("duress").and_then(serde_json::Value::as_str) {
                None => None,
                Some(code) => match crate::signin::validate_candidate(code) {
                    Ok(code) => Some(code),
                    Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
                },
            };
            let was_on = api.schizo.on();
            // The code may not be the password, so the answer tells the two apart.
            let tried = duress.as_ref().filter(|_| on && full);
            if let Some(Err(wait)) = tried.map(|_| Guesses::Password(owner.name()).spend(&api)) {
                return *wait;
            }
            let is_password = |code: &crate::setup::Secret| {
                api.people
                    .check_password(owner.name(), code)
                    .unwrap_or(true)
            };
            if let Err(e) =
                api.schizo
                    .set(on, full, duress.as_ref(), is_password, crate::login::now())
            {
                return Reply::error_response(&e);
            }
            if on && !was_on {
                Api::leave_market(&api);
                match api.backend.serialized(crate::losos::cmd_schizo_tor) {
                    Ok(Some(job)) => {
                        tracing::info!(job = %job, "schizo mode: giving the box a Tor address");
                    }
                    Ok(None) => {}
                    Err(e) => {
                        tracing::warn!(error = %e, "schizo mode could not give the box a Tor address");
                    }
                }
            }
            match api.schizo.status() {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => Reply::error_response(&e),
            }
        }).await
    }
}
