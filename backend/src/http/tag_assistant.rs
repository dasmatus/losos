//! Saving an assistant of LosOS Tag. Both halves ask another program, the
//! box's models and then Synapse, so they run off the HTTP workers.

use actix_web::error::InternalError;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

use super::{audit_outcome, err, gate_at, tag_who, Api};
use crate::sent::Sent;
use crate::tag::Assistant;

/// The most bytes a save may carry: a long prompt, escaped, and its lists.
#[repr(u32)]
enum Body {
    MostBytes = 65536,
}

/// An assistant as `person` sent it.
pub(super) struct Saving {
    person: String,
    admin: bool,
    next: Assistant,
}

impl Saving {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/api/tag/assistants")
                .app_data(Saving::config())
                .route(web::post().to(Saving::post)),
        );
    }

    /// Typed body only, capped, and refused with the reason.
    fn config() -> web::JsonConfig {
        web::JsonConfig::default()
            .limit(Body::MostBytes as usize)
            .error_handler(|why, _| {
                let answer = err(StatusCode::BAD_REQUEST, &format!("an assistant: {why}"));
                InternalError::from_response(why, answer).into()
            })
    }

    /// `POST /api/tag/assistants`: one assistant's persona, by its maker
    /// (or any assistant's, by an administrator).
    async fn post(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<Sent<Assistant>>,
    ) -> HttpResponse {
        let route = "/api/tag/assistants";
        let who = match gate_at(&api, &req, route, None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let (person, admin) = tag_who(&who);
        let saving = Saving::of(person, admin, body.into_inner().0);
        let answer = saving.answer(api.clone()).await;
        audit_outcome(&api, &req, route, &answer, &who);
        answer
    }

    /// An owner an administrator leaves out is the box's own (`everyone`);
    /// a person always makes their own.
    fn of(person: String, admin: bool, mut next: Assistant) -> Self {
        if next.owner.is_empty() {
            next.owner = if admin {
                crate::tag::TagName::Everyone.text().to_string()
            } else {
                person.clone()
            };
        }
        Saving {
            person,
            admin,
            next,
        }
    }

    async fn answer(self, api: web::Data<Api>) -> HttpResponse {
        match web::block(move || self.save(&api)).await {
            Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
            Ok(Err(why)) => err(StatusCode::BAD_REQUEST, &why),
            Err(why) => err(StatusCode::INTERNAL_SERVER_ERROR, &why.to_string()),
        }
    }

    fn save(self, api: &Api) -> Result<(), String> {
        let localpart = crate::tag::TagName::matrix_localpart(&self.next.slug);
        let display = self.next.display.clone();
        api.tag
            .save_assistant(&self.person, self.admin, self.next)?;
        if let Err(error) = api.chat.ensure_agent(&localpart, &display) {
            tracing::warn!(%error, agent = %localpart, "could not mint the assistant's Matrix user");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn owner(admin: bool, named: &str) -> String {
        let body = json!({ "slug": "gardener", "display": "Gardener", "clearance": "internal", "owner": named });
        let next = serde_json::from_value(body).unwrap();
        Saving::of("eva".into(), admin, next).next.owner
    }

    #[test]
    fn an_owner_left_out_is_the_person_or_the_box() {
        assert_eq!(owner(false, ""), "eva");
        assert_eq!(owner(true, ""), crate::tag::TagName::Everyone.text());
        assert_eq!(owner(true, "adam"), "adam");
    }
}
