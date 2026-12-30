//! Changing one's own password, or the owner's.

use crate::http::devices::marks::LoginMarks;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::losos::cmd_set_password;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Changing one's own password, or the owner's.
pub(in crate::http) struct OwnPassword;

impl OwnPassword {
    pub(in crate::http) async fn post_set_password(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/set-password", true, |who| match who {
            Principal::Person(p) => Self::post_own_password(&api, p, &body),
            Principal::Spare => Self::post_set_password_inner(&api, &body),
            Principal::Edge => Reply::err(StatusCode::FORBIDDEN, "the edge has no password here"),
            Principal::Companion(_) => {
                Reply::err(StatusCode::FORBIDDEN, "the LosOS companion only reads")
            }
            Principal::Backups(_) => {
                Reply::err(StatusCode::FORBIDDEN, "backups do not change passwords")
            }
            Principal::Directory(_) => {
                Reply::err(StatusCode::FORBIDDEN, "a joined computer only reads")
            }
        })
        .await
    }

    /// A person changing their own password: the one LosOS Login checks, and
    /// for the person who owns the box (`State::owner`), their LosOS Repos
    /// account's too, so one password keeps opening both.
    fn post_own_password(api: &Api, person: &crate::people::Person, body: &[u8]) -> HttpResponse {
        let shape = r#"body must be JSON: {"password": "..."}"#;
        let Some(password) = serde_json::from_slice::<serde_json::Value>(body)
            .ok()
            .and_then(|d| {
                d.get("password")
                    .and_then(|p| p.as_str())
                    .map(str::to_string)
            })
        else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        let secret = match api.new_password(person.name(), &password) {
            Ok(s) => s,
            Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &e),
        };
        if api
            .people
            .check_password(person.name(), &secret)
            .unwrap_or(false)
        {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                "that is the password you have now; choose a new one",
            );
        }
        let name = person.name().clone();
        Reply::run(api, move |l| {
            use crate::losos::Losos;
            api.people.set_password(&name, &secret)?;
            LoginMarks::note_password(api, &name);
            // The owner's LosOS Repos account keeps the same password.
            if l.load_state()?.owner().as_deref() == Some(name.as_str()) {
                cmd_set_password(l, crate::setup::DEFAULT_ADMIN_USER, &password)?;
            }
            Ok(serde_json::json!({ "name": name, "changed": true }))
        })
    }

    fn post_set_password_inner(api: &Api, body: &[u8]) -> HttpResponse {
        let shape = r#"body must be JSON: {"user": "...", "password": "..."}"#;
        let Ok(doc) = serde_json::from_slice::<serde_json::Value>(body) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        // `user` is optional: the box has one owner account, and the wizard
        // should not have to know its name to reset it.
        let user = match doc.get("user") {
            None | Some(serde_json::Value::Null) => crate::setup::DEFAULT_ADMIN_USER.to_string(),
            Some(serde_json::Value::String(u)) => u.clone(),
            Some(_) => return Reply::err(StatusCode::BAD_REQUEST, shape),
        };
        let Some(password) = doc.get("password").and_then(|p| p.as_str()) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        // Validated a second time inside the command; here it turns "too short"
        // into a 400 to show next to the field, not a 500.
        if let Err(e) = api.new_owner_password(password) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        if let Err(e) = crate::setup::validate_user(&user) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        let password = password.to_string();
        Reply::run(api, |b| {
            use crate::losos::Losos;
            let mut out = cmd_set_password(b, &user, &password)?;
            // The owner signs in to LosOS Login with it. A box claimed before
            // sign-in went through LosOS Login has no owner there yet; its
            // first account is made by the claim with the spare key.
            let owner = if user == crate::setup::DEFAULT_ADMIN_USER {
                b.load_state()?.into_owner()
            } else {
                None
            };
            match owner {
                Some(owner) => {
                    let secret = crate::setup::validate_password(&password)
                        .map_err(|e| anyhow::anyhow!(e))?;
                    api.people.set_password(&owner, &secret)?;
                    LoginMarks::note_password(api, &owner);
                }
                None => out["changed"] = serde_json::Value::Bool(false),
            }
            Ok(out)
        })
    }
}
