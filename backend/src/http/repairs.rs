//! Repairs with OpenCode: how they stand, and asking for one.

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_repair_core::Kind;
use losos_wire_core::field::Field;
use serde_json::json;

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::repair::{NotStarted, OnBox, OwnApi, Repairs};

pub(in crate::http) struct RepairRoutes;

impl RepairRoutes {
    /// The repairs, with their thread running.
    pub(in crate::http) fn start(api: &Api) -> web::Data<Repairs> {
        let own = OwnApi::new(api.port, api.token.clone());
        let repairs = Repairs::new(OnBox::new(api.backend.clone(), own, api.tag.clone()));
        repairs.start();
        web::Data::from(repairs)
    }

    pub(in crate::http) fn add(config: &mut web::ServiceConfig) {
        config
            .route("/api/repairs", web::get().to(Self::get_repairs))
            .route("/api/repairs", web::post().to(Self::post_repair));
    }

    /// `GET /api/repairs`: the limits, what is being repaired and what was.
    async fn get_repairs(
        api: web::Data<Api>,
        repairs: web::Data<Repairs>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/repairs", false, || {
            HttpResponse::Ok().json(repairs.view())
        })
        .await
    }

    /// `POST /api/repairs` `{kind: "app"|"service", id, lang?}`: repair this
    /// one now.
    async fn post_repair(
        api: web::Data<Api>,
        repairs: web::Data<Repairs>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/repairs", true, || {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let kind = Field::text(&doc, "kind").and_then(|kind| Kind::named(&kind));
            let (Some(kind), Some(id)) = (kind, Field::text(&doc, "id")) else {
                let form = r#"body must be JSON: {"kind": "app" or "service", "id": "<id>"}"#;
                return Reply::err(StatusCode::BAD_REQUEST, form);
            };
            let lang = Field::text(&doc, "lang").unwrap_or_default();
            match repairs.ask(kind, &id, &lang) {
                Ok(()) => HttpResponse::Accepted().json(repairs.view()),
                Err(why) => Self::refused(&why),
            }
        })
        .await
    }

    fn refused(why: &NotStarted) -> HttpResponse {
        let mut body = json!({ "error": why.to_string() });
        if let NotStarted::Paused(code, until) = why {
            body["reason"] = json!(code);
            body["until"] = json!(until);
        }
        let status = match why {
            NotStarted::Unknown => StatusCode::NOT_FOUND,
            _ => StatusCode::CONFLICT,
        };
        HttpResponse::build(status).json(body)
    }
}
