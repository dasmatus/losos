//! Signing a person's page in to LosOS Chat.

use crate::http::guard::Guard;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};

/// Signing a person's page in to LosOS Chat.
pub(in crate::http) struct ChatSession;

impl ChatSession {
    /// A refusal from chat, as `{"error": ...}` at its own status.
    pub(in crate::http) fn chat_refused(error: &crate::chat::ChatError) -> HttpResponse {
        if !matches!(
            error,
            crate::chat::ChatError::NotForYou(_) | crate::chat::ChatError::Off
        ) {
            tracing::warn!(error = %error, "chat");
        }
        Reply::err(
            StatusCode::from_u16(error.status()).unwrap_or(StatusCode::BAD_GATEWAY),
            &error.to_string(),
        )
    }

    /// `GET /api/chat`: whether the box runs chat, and its server name.
    pub(in crate::http) async fn get_chat(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let mut asked = false;
        let refused = Guard::guarded(&api, &req, "/api/chat", false, || {
            asked = true;
            HttpResponse::Ok().finish()
        })
        .await;
        if !asked {
            return refused;
        }
        if !api.chat.live() {
            return Self::chat_refused(&crate::chat::ChatError::Off);
        }
        // Every call below waits on the homeserver: off the server's workers, or
        // a slow answer holds up every request on the same worker, nginx's
        // /internal/chat/authz included.
        let api = api.clone();
        match web::block(move || api.chat.view()).await {
            Ok(view) => {
                HttpResponse::Ok().json(crate::chat_gifs::Environment::gifs().joined_to(view))
            }
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// The person LosOS Login signed in, for the chat routes; the refusal
    /// otherwise (chat is a person's, never the spare key's or the edge's).
    pub(in crate::http) fn chat_person(
        api: &web::Data<Api>,
        req: &HttpRequest,
        route: &str,
        writes: bool,
    ) -> Result<crate::people::Person, Box<HttpResponse>> {
        let mut person = None;
        let refused = Guard::guarded_at(api, req, route, None, writes, |who| match who.person() {
            Some(p) => {
                person = Some(p.clone());
                HttpResponse::Ok().finish()
            }
            None => Self::chat_refused(&crate::chat::ChatError::NotForYou(
                "sign in with LosOS Login to use chat".to_string(),
            )),
        });
        person.ok_or_else(|| Box::new(refused))
    }

    /// `GET /api/chat/people`: everyone on the box chat can reach, each with
    /// an account made, for "Message someone" and invites. A person only.
    pub(in crate::http) async fn get_chat_people(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        if let Err(refused) = Self::chat_person(&api, &req, "/api/chat/people", false) {
            return *refused;
        }
        let api = api.clone();
        let answer = web::block(move || {
            let everyone = api.people.list().map_err(|e| e.to_string())?;
            Ok::<_, String>(api.chat.people(&everyone))
        })
        .await;
        match answer {
            Ok(Ok(Ok(list))) => HttpResponse::Ok().json(serde_json::json!({ "people": list })),
            Ok(Ok(Err(e))) => Self::chat_refused(&e),
            Ok(Err(e)) => {
                HttpResponse::InternalServerError().json(serde_json::json!({ "error": e }))
            }
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// `POST /api/chat/session` `{"device"?: "...", "deviceName"?: "..."}`:
    /// a device signed in to chat for the person LosOS Login signed in. Never
    /// for the spare key or the edge: chat is a person's.
    pub(in crate::http) async fn post_chat_session(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let person = match Self::chat_person(&api, &req, "/api/chat/session", true) {
            Ok(p) => p,
            Err(refused) => return *refused,
        };
        let doc = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
        let field = |k: &str| {
            doc.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let (device, device_name) = (field("device"), field("deviceName"));
        let api = api.clone();
        let made = web::block(move || {
            api.chat
                .session(&person, device.as_deref(), device_name.as_deref())
        })
        .await;
        match made {
            Ok(Ok(s)) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(serde_json::json!({
                    "userId": s.user_id(),
                    "accessToken": s.access_token(),
                    "deviceId": s.device_id(),
                    "homeserver": "/",
                })),
            Ok(Err(e)) => Self::chat_refused(&e),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// `POST /api/chat/openid`: a Matrix OpenID token for the person LosOS Login
    /// signed in, for another box to learn their chat address from
    /// (`crate::chat::Chat::openid`). The chat page's "tell that box who you
    /// are" asks for it; never the spare key or the edge.
    pub(in crate::http) async fn post_chat_openid(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        let person = match Self::chat_person(&api, &req, "/api/chat/openid", true) {
            Ok(p) => p,
            Err(refused) => return *refused,
        };
        let api = api.clone();
        match web::block(move || api.chat.openid(&person)).await {
            Ok(Ok(token)) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(token),
            Ok(Err(e)) => Self::chat_refused(&e),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }
}
