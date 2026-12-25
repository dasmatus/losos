//! The box's own password rules (`crate::password_rules`): reading them,
//! saving them, and holding every new password to them.

use std::future::ready;

use actix_web::error::InternalError;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

use super::{err, error_response, not_standalone, Api, Guard};
use crate::password_rules::{PasswordRules, Setting};
use crate::sent::Sent;
use crate::setup::Secret;

/// What `POST /api/people/password-rules` takes.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Wanted {
    /// The rules in their language; empty for none.
    script: String,
    /// A password that keeps every rule, checked and thrown away.
    #[serde(default)]
    example: String,
}

/// The most bytes a save may carry: the longest script, every byte escaped.
#[repr(u32)]
enum Body {
    MostBytes = 262_144,
}

impl Wanted {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/password-rules", web::get().to(Wanted::read))
            .service(
                web::resource("/api/people/password-rules")
                    .app_data(Wanted::config())
                    .route(web::post().to(Wanted::save)),
            );
    }

    /// Typed body only, capped, and refused with the shape named.
    fn config() -> web::JsonConfig {
        web::JsonConfig::default()
            .limit(Body::MostBytes as usize)
            .error_handler(|why, _| {
                let answer = err(
                    StatusCode::BAD_REQUEST,
                    &format!(
                        "body must be JSON: {{\"script\": \"...\", \"example\": \"...\"}} ({why})"
                    ),
                );
                InternalError::from_response(why, answer).into()
            })
    }

    /// `GET /api/password-rules`: anyone signed in, since anyone may be
    /// choosing a new password.
    async fn read(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        Guard::guarded(&api, &req, "/api/password-rules", false, || {
            HttpResponse::Ok().json(api.login.password_rules())
        })
    }

    /// `POST /api/people/password-rules`: replace them all.
    async fn save(
        api: web::Data<Api>,
        req: HttpRequest,
        wanted: web::Json<Sent<Wanted>>,
    ) -> HttpResponse {
        ready(()).await;
        let wanted = wanted.into_inner().into_value();
        Guard::guarded_as(&api, &req, "/api/people/password-rules", true, |who| {
            if !api.people.headers() {
                return not_standalone();
            }
            let name = who.person().map_or("", |person| person.name().as_str());
            let setting = Setting::new(name, crate::login::now());
            let rules = PasswordRules::new(wanted.script);
            let people = match api.people.list() {
                Ok(people) => people,
                Err(why) => return error_response(&why),
            };
            let names = people.iter().map(|person| person.name().as_str());
            let fits = rules
                .validate(&wanted.example, setting)
                .and_then(|()| rules.suit(&wanted.example, setting, names));
            if let Err(why) = fits {
                return err(StatusCode::BAD_REQUEST, &why);
            }
            match api.login.set_password_rules(&rules) {
                Ok(()) => HttpResponse::Ok().json(rules),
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
        let setting = Setting::new(name, crate::login::now());
        self.login.password_rules().keep(password, setting)?;
        Ok(secret)
    }

    /// [`Api::new_password`] for whoever claimed the box, set with the
    /// spare key by a caller that does not know their sign-in name.
    pub(super) fn new_owner_password(&self, password: &str) -> Result<Secret, String> {
        let people = self.people.list().unwrap_or_default();
        let owner = people.iter().find(|person| {
            person
                .groups()
                .iter()
                .any(|group| group == crate::people::OWNER)
        });
        self.new_password(owner.map_or("", |person| person.name().as_str()), password)
    }
}
