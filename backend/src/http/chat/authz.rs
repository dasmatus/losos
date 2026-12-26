//! What nginx asks before a request to the homeserver or a Cloud share.

use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};
use std::time::Instant;

/// What nginx asks before a request to the homeserver or a Cloud share.
pub(in crate::http) struct ChatAuthz;

impl ChatAuthz {
    /// `GET /internal/cloud-share`: whose request to LosOS Cloud's share this
    /// is, for nginx (`crate::cloud_share`). Always a 200; the person, if any,
    /// in the headers nginx reads from LosOS Login's answers too. Only with
    /// LosOS Login on: without it nginx does not ask, and nobody is named.
    pub(in crate::http) async fn get_cloud_share(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        if !api.people.headers() {
            return HttpResponse::Ok().finish();
        }
        let authorization = req
            .headers()
            .get(actix_web::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let api = api.clone();
        let answer = web::block(move || {
            let mut backend = api.backend.clone();
            api.share.answer(
                &api.people,
                &mut backend,
                authorization.as_deref(),
                Instant::now(),
            )
        })
        .await;
        match answer {
            Ok(crate::cloud_share::Answer::Person(p)) => HttpResponse::Ok()
                .insert_header(("Remote-User", p.name().as_str()))
                .insert_header(("Remote-Groups", p.groups().join(",")))
                .insert_header(("Remote-Name", p.display_name().as_str()))
                .finish(),
            _ => HttpResponse::Ok().finish(),
        }
    }

    /// `GET /internal/chat/authz`: nginx's question before every request to the
    /// homeserver's client and media APIs. 200 goes on, 401 is "sign in with
    /// LosOS Login", 403 is "not yours". nginx alone asks it (`modules/chat.nix`).
    pub(in crate::http) async fn get_chat_authz(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        let header = |k: &str| {
            req.headers()
                .get(k)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        let asked = crate::chat::Asked::build()
            .cookie(header("cookie"))
            .original_url(header("x-original-url").unwrap_or_default())
            .original_method(header("x-original-method").unwrap_or_default())
            .forwarded_for(header("x-forwarded-for").unwrap_or_default())
            .done();
        let presented =
            crate::chat::Presented::of(header("authorization").as_deref(), asked.original_url());
        if presented == crate::chat::Presented::Ambiguous {
            return HttpResponse::Forbidden().finish();
        }
        let token = presented.token().map(str::to_string);
        let api = api.clone();
        let verdict = web::block(move || {
            let now = crate::login::now();
            let muted = |name: &str| api.moderation.muted(name, now).is_some();
            api.chat
                .authorize(&api.people, &asked, token.as_deref(), &muted)
        })
        .await;
        match verdict {
            Ok(Ok(crate::chat::Verdict::Allow)) => HttpResponse::Ok().finish(),
            Ok(Ok(crate::chat::Verdict::SignIn)) => HttpResponse::Unauthorized().finish(),
            Ok(Ok(crate::chat::Verdict::Refuse)) => HttpResponse::Forbidden().finish(),
            Ok(Err(crate::chat::ChatError::Off)) => HttpResponse::NotFound().finish(),
            Ok(Err(e)) => {
                tracing::warn!(error = %e, "chat authz");
                HttpResponse::ServiceUnavailable().finish()
            }
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }
}
