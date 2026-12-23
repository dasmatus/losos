//! Saving an assistant of LosOS Tag. Both halves ask another program, the
//! box's models and then Synapse, so they run off the HTTP workers.

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;

use super::{audit_outcome, err, gate_at, tag_who, Api};
use crate::tag::Assistant;

/// An assistant as `person` sent it.
pub(super) struct Saving {
    person: String,
    admin: bool,
    next: Assistant,
}

impl Saving {
    /// `POST /api/tag/assistants`: one assistant's persona, by its maker
    /// (or any assistant's, by an administrator).
    pub(super) async fn post(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<Value>,
    ) -> HttpResponse {
        let route = "/api/tag/assistants";
        let who = match gate_at(&api, &req, route, None, true) {
            Ok(who) => who,
            Err(refused) => return *refused,
        };
        let (person, admin) = tag_who(&who);
        let answer = match Saving::read(person, admin, body.into_inner()) {
            Ok(saving) => saving.answer(api.clone()).await,
            Err(why) => err(StatusCode::BAD_REQUEST, &why),
        };
        audit_outcome(&api, &req, route, &answer, &who);
        answer
    }

    /// An owner an administrator leaves out is the box's own (`everyone`);
    /// a person always makes their own.
    fn read(person: String, admin: bool, mut body: Value) -> Result<Self, String> {
        if let Some(fields) = body.as_object_mut() {
            let named = fields.get("owner").and_then(Value::as_str).unwrap_or("");
            if named.is_empty() {
                let owner = if admin { crate::tag::EVERYONE } else { &person };
                fields.insert("owner".into(), owner.into());
            }
        }
        let next = serde_json::from_value(body).map_err(|why| format!("an assistant: {why}"))?;
        Ok(Saving {
            person,
            admin,
            next,
        })
    }

    async fn answer(self, api: web::Data<Api>) -> HttpResponse {
        match web::block(move || self.save(&api)).await {
            Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
            Ok(Err(why)) => err(StatusCode::BAD_REQUEST, &why),
            Err(why) => err(StatusCode::INTERNAL_SERVER_ERROR, &why.to_string()),
        }
    }

    fn save(self, api: &Api) -> Result<(), String> {
        let localpart = crate::tag::matrix_localpart(&self.next.slug);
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

    fn owner(admin: bool, body: Value) -> String {
        let saving = Saving::read("eva".into(), admin, body).unwrap();
        saving.next.owner
    }

    #[test]
    fn an_owner_left_out_is_the_person_or_the_box() {
        let body = json!({ "slug": "gardener", "display": "Gardener", "clearance": "internal", "owner": "" });
        assert_eq!(owner(false, body.clone()), "eva");
        assert_eq!(owner(true, body), crate::tag::EVERYONE);
    }

    #[test]
    fn a_body_that_is_no_assistant_is_refused() {
        assert!(Saving::read("eva".into(), true, json!([1])).is_err());
    }
}
