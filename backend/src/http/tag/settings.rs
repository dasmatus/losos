//! LosOS Tag's areas, skills and clearances.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::tag::reader::TagReader;
use crate::http::Api;
use crate::sent::Sent;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// LosOS Tag's areas, skills and clearances.
pub(in crate::http) struct TagSettings;

impl TagSettings {
    /// `POST /api/tag/areas`: grade one piece of the box's data. A person
    /// grades their own; an administrator grades anyone's, the body's `owner`
    /// taken when they name another.
    pub(in crate::http) async fn post_tag_area(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<serde_json::Value>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/areas", true, |who| {
            let (person, admin) = TagReader::tag_who(who);
            let value = body.into_inner();
            let mut next = match Sent::<crate::tag::Area>::read(value) {
                Ok(next) => next,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &format!("an area: {e}")),
            };
            // A body without an owner grades the caller's own; the spare key
            // grades the box's shared ground.
            if next.owner().is_empty() {
                next.set_owner(if admin {
                    crate::tag::TagName::Everyone.text().to_string()
                } else {
                    person.clone()
                });
            }
            match api.tag.put_area(&person, admin, next) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Err(e) => Reply::err(StatusCode::BAD_REQUEST, &e),
            }
        })
        .await
    }

    /// `POST /api/tag/skills`: a skill, beside the seeded LosOS ones.
    pub(in crate::http) async fn post_tag_skill(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<serde_json::Value>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/skills", true, |who| {
            let (person, admin) = TagReader::tag_who(who);
            let mut value = body.into_inner();
            if value
                .get("owner")
                .is_none_or(|v| v.as_str().unwrap_or("").is_empty())
            {
                value["owner"] = serde_json::Value::from(if admin {
                    crate::tag::TagName::Everyone.text().to_string()
                } else {
                    person.clone()
                });
            }
            let next: crate::tag::Skill = match Sent::read(value) {
                Ok(next) => next,
                Err(e) => return Reply::err(StatusCode::BAD_REQUEST, &format!("a skill: {e}")),
            };
            match api.tag.put_skill(&person, admin, next) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Err(e) => Reply::err(StatusCode::BAD_REQUEST, &e),
            }
        })
        .await
    }

    /// `DELETE /api/tag/skills/{slug}`: a skill's own maker, a seed by an
    /// administrator.
    pub(in crate::http) async fn delete_tag_skill(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/skills/{slug}", true, |who| {
            let (person, admin) = TagReader::tag_who(who);
            match api.tag.drop_skill(&person, admin, &path.into_inner()) {
                Ok(()) => HttpResponse::Ok().json(serde_json::json!({ "ok": true })),
                Err(e) => Reply::err(StatusCode::BAD_REQUEST, &e),
            }
        })
        .await
    }

    /// `POST /api/tag/clearance`: a person sets their own companion's
    /// clearance: `{ "level" }`.
    pub(in crate::http) async fn post_tag_clearance(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<serde_json::Value>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag/clearance", true, |who| {
            let (person, _admin) = TagReader::tag_who(who);
            // One of the three visibilities, shared with LosOS Repos; any
            // other value, including an old level name, is refused.
            let Some(level) = body
                .get("level")
                .and_then(serde_json::Value::as_str)
                .and_then(crate::tag::Visibility::parse)
            else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    "which visibility? private, internal or public",
                );
            };
            api.tag.put_clearance(&person, level);
            HttpResponse::Ok().json(serde_json::json!({ "ok": true }))
        })
        .await
    }
}
