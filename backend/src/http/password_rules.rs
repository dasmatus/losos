//! The box's own password rules (`crate::password_rules`): reading them,
//! saving them, and holding every new password to them.

use std::future::ready;

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

use super::{err, error_response, guarded, guarded_as, not_standalone, Api};
use crate::password_rules::{PasswordRules, Setting};
use crate::setup::Secret;

/// What `POST /api/people/password-rules` takes.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wanted {
    rules: PasswordRules,
    /// A password that keeps every rule, checked and thrown away.
    #[serde(default)]
    example: String,
}

impl Wanted {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/password-rules", web::get().to(Wanted::read))
            .route("/api/people/password-rules", web::post().to(Wanted::save));
    }

    /// `GET /api/password-rules`: anyone signed in, since anyone may be
    /// choosing a new password.
    async fn read(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/password-rules", false, || {
            HttpResponse::Ok().json(api.login.password_rules())
        })
    }

    /// `POST /api/people/password-rules`: replace them all.
    async fn save(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        ready(()).await;
        guarded_as(&api, &req, "/api/people/password-rules", true, |who| {
            if !api.people.headers {
                return not_standalone();
            }
            let wanted = match serde_json::from_slice::<Wanted>(&body) {
                Ok(wanted) => wanted,
                Err(why) => {
                    return err(
                        StatusCode::BAD_REQUEST,
                        &format!("body must be JSON: {{\"rules\": {{\"rules\": [...]}}, \"example\": \"...\"}} ({why})"),
                    )
                }
            };
            let setting = Setting {
                name: who.person().map_or("", |person| person.name.as_str()),
                now: crate::login::now(),
            };
            if let Err(why) = wanted.rules.validate(&wanted.example, setting) {
                return err(StatusCode::BAD_REQUEST, &why);
            }
            match api.login.set_password_rules(&wanted.rules) {
                Ok(()) => HttpResponse::Ok().json(wanted.rules),
                Err(why) => error_response(&why),
            }
        })
    }
}

impl Api {
    /// A new password for `name`, held to the four rules every password
    /// keeps and then to the box's own.
    pub(super) fn new_password(&self, name: &str, password: &str) -> Result<Secret, String> {
        let secret = crate::setup::validate_password(password)?;
        let setting = Setting {
            name,
            now: crate::login::now(),
        };
        self.login.password_rules().keep(password, setting)?;
        Ok(secret)
    }

    /// [`Api::new_password`] for whoever claimed the box, set with the
    /// spare key by a caller that does not know their sign-in name.
    pub(super) fn new_owner_password(&self, password: &str) -> Result<Secret, String> {
        let people = self.people.list().unwrap_or_default();
        let owner = people.iter().find(|person| {
            person
                .groups
                .iter()
                .any(|group| group == crate::people::OWNER)
        });
        self.new_password(owner.map_or("", |person| person.name.as_str()), password)
    }
}
