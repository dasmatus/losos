//! Which pictures a person sees blurred.

// The blur and the nudity warning are drawn by the person's browser; these
// routes only keep and answer the settings (`crate::pictures`).

use crate::http::asked::Asked;
use crate::http::chat::contacts::ContactPicker;
use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Which pictures a person sees blurred.
pub(in crate::http) struct PictureRoutes;

impl PictureRoutes {
    /// A refusal from the picture settings, with the word the page keys on.
    pub(in crate::http) fn pictures_error(error: &anyhow::Error) -> HttpResponse {
        match error.downcast_ref::<crate::pictures::Refused>() {
            Some(r) => HttpResponse::Forbidden()
                .json(serde_json::json!({ "error": r.to_string(), "code": r.code() })),
            None => Reply::error_response(error),
        }
    }

    fn own_pictures(
        who: &Principal,
        command: impl FnOnce(&crate::people::Person) -> anyhow::Result<crate::pictures::Settings>,
    ) -> HttpResponse {
        let Some(person) = who.person() else {
            return Reply::err(
                StatusCode::CONFLICT,
                "the spare key has no account of its own",
            );
        };
        match command(person) {
            Ok(s) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(s.render()),
            Err(e) => Self::pictures_error(&e),
        }
    }

    /// `GET /api/pictures`: the caller's own picture settings.
    pub(in crate::http) async fn get_pictures(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/pictures", false, |who| {
            Self::own_pictures(who, |p| api.pictures.get(p.name()))
        })
        .await
    }

    /// `POST /api/pictures`: `{"blur": "everyone|strangers|nobody",
    /// "nudityCheck": bool}`, each optional. 403 `adultRequired` or
    /// `childAccount` when the age mark does not allow it.
    pub(in crate::http) async fn post_pictures(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/pictures", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let change = match crate::pictures::Change::parse(&doc) {
                Ok(c) => c,
                Err(why) => return Reply::err(StatusCode::BAD_REQUEST, &why),
            };
            Self::own_pictures(who, |p| api.pictures.set(p.name(), &change))
        })
        .await
    }

    /// `POST /api/pictures/trust`: `{"id": "@bo:box.local" | "bo@example.org",
    /// "trusted": bool}`. A trusted sender's pictures are never blurred.
    pub(in crate::http) async fn post_pictures_trust(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/pictures/trust", true, |who| {
            let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
            let (Some(id), Some(trusted)) = (
                doc.get("id").and_then(serde_json::Value::as_str),
                doc.get("trusted").and_then(serde_json::Value::as_bool),
            ) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"id": "...", "trusted": true}"#,
                );
            };
            Self::own_pictures(who, |p| api.pictures.trust(p.name(), id, trusted))
        })
        .await
    }

    /// `GET /api/pictures/sender?id=`: whether pictures from this chat ID or
    /// address show at once for the caller. `{"shown": bool, "because":
    /// "trusted|known|setting"|null, "nudityCheck": bool}`. "known" means on
    /// this box or in the caller's contacts, asked only for `strangers`.
    pub(in crate::http) async fn get_pictures_sender(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        let mut person = None;
        let refused = Guard::guarded_as(&api, &req, "/api/pictures/sender", false, |who| match who
            .person()
        {
            Some(p) => {
                person = Some(p.clone());
                HttpResponse::Ok().finish()
            }
            None => Reply::err(
                StatusCode::CONFLICT,
                "the spare key has no account of its own",
            ),
        })
        .await;
        let Some(person) = person else {
            return refused;
        };
        let Some(sender) = Asked::query_map(&req)
            .get("id")
            .and_then(|id| crate::pictures::Sender::valid(id))
        else {
            return Reply::err(
                StatusCode::BAD_REQUEST,
                "id is a chat ID such as @ana:box.local or a mail address",
            );
        };
        let worker = api.clone();
        let answer = web::block(move || -> anyhow::Result<serde_json::Value> {
            let settings = worker.pictures.get(person.name())?;
            let because =
                settings.shown_because(&sender, || Self::sender_known(&worker, &person, &sender));
            Ok(serde_json::json!({
                "shown": because.is_some(),
                "because": because,
                "nudityCheck": settings.nudity_check(),
            }))
        })
        .await;
        match answer {
            Ok(Ok(v)) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(v),
            Ok(Err(e)) => Reply::error_response(&e),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// Whether `sender` is a person on this box or in `person`'s contacts.
    fn sender_known(api: &Api, person: &crate::people::Person, sender: &str) -> bool {
        let same = |s: &str| s.eq_ignore_ascii_case(sender);
        if ContactPicker::contacts_neighbours(api).iter().any(|n| {
            *n.name() != *person.name()
                && (n.matrix_id().as_deref().is_some_and(same)
                    || n.email().as_deref().is_some_and(same))
        }) {
            return true;
        }
        if !api.contacts {
            return false;
        }
        let login = if person.groups().iter().any(|g| g == crate::people::OWNER) {
            crate::app_names::OWNER_ACCOUNT.to_string()
        } else {
            person.name().clone()
        };
        let want = if sender.starts_with('@') {
            crate::cloud::contacts::Want::Matrix
        } else {
            crate::cloud::contacts::Want::Email
        };
        let book = crate::contacts::Book::matches(&mut api.backend.clone(), &login, sender, want);
        book.known_matrix_ids().iter().any(|id| same(id))
            || book.matches().iter().any(|r| {
                r.suggestion().matrix_id().as_deref().is_some_and(same)
                    || r.suggestion().emails().iter().any(|e| same(e))
            })
    }
}
