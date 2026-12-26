//! Super duper secure messaging's routes: a signed-in person's own `SimpleX`
//! profile. Every route answers 404 `off` while the mode is off.

#![forbid(unsafe_code)]

use crate::http::chat::session::ChatSession;
use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use super::Api;
use crate::super_duper_secure::{Bridge, Error, WsTransport};

mod refusal;
mod writes;

use refusal::Refusal;
use writes::Shape;

/// An answer other than the one asked for, boxed: it is large.
type No = Box<HttpResponse>;

/// The mode's handlers, registered by [`SecureChat::routes`].
pub(super) struct SecureChat;

impl SecureChat {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/api/chat/super-duper-secure",
            web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                SecureChat::state(&api, &req)
            }),
        )
        .route(
            "/api/chat/super-duper-secure/contacts",
            web::get().to(SecureChat::contacts),
        )
        .route(
            "/api/chat/super-duper-secure/chats",
            web::get().to(SecureChat::chats),
        )
        .route(
            "/api/chat/super-duper-secure/messages",
            web::get().to(SecureChat::messages),
        )
        .service(
            web::resource("/api/chat/super-duper-secure/group")
                .app_data(Shape::Group.config())
                .route(web::post().to(SecureChat::group)),
        )
        .route(
            "/api/chat/super-duper-secure/invite",
            web::post().to(SecureChat::invite),
        )
        .service(
            web::resource("/api/chat/super-duper-secure/connect")
                .app_data(Shape::Connect.config())
                .route(web::post().to(SecureChat::connect)),
        )
        .service(
            web::resource("/api/chat/super-duper-secure/send")
                .app_data(Shape::Send.config())
                .route(web::post().to(SecureChat::send)),
        );
    }

    /// `GET`: the mode is on; `suggestions` when those are on too.
    fn state(api: &web::Data<Api>, req: &HttpRequest) -> HttpResponse {
        if let Err(answer) = Caller::of(api, req) {
            return *answer;
        }
        let suggestions =
            std::env::var("LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS").as_deref() == Ok("1");
        HttpResponse::Ok().json(json!({ "on": true, "suggestions": suggestions }))
    }

    /// `GET …/contacts`: the person's own `SimpleX` contacts.
    async fn contacts(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        match Caller::of(&api, &req) {
            Ok(c) => {
                c.run(
                    "contacts",
                    super::super::super_duper_secure::Bridge::contacts,
                )
                .await
            }
            Err(answer) => *answer,
        }
    }

    /// `GET …/chats`: the person's own contacts and groups.
    async fn chats(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        match Caller::of(&api, &req) {
            Ok(c) => {
                c.run("chats", super::super::super_duper_secure::Bridge::chats)
                    .await
            }
            Err(answer) => *answer,
        }
    }

    /// `GET …/messages?kind=contact|group&id=<id>[&after=<itemId>]`.
    async fn messages(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let made = Caller::of(&api, &req).and_then(|c| {
            let query = web::Query::<std::collections::HashMap<String, String>>::from_query(
                req.query_string(),
            );
            let q = query
                .map_err(|_| Refusal::bad("invalid query"))?
                .into_inner();
            let id = q.get("id").and_then(|v| v.parse().ok());
            let chat = Refusal::chat(q.get("kind").map(String::as_str), id)?;
            let after = q.get("after").map(|a| a.parse::<i64>());
            let after = after.transpose();
            let after = after.map_err(|_| Refusal::bad("after must be an integer"))?;
            Ok((c, chat, after))
        });
        match made {
            Ok((c, chat, after)) => {
                c.run("messages", move |b, name, shown| {
                    b.messages(name, shown, chat, after)
                })
                .await
            }
            Err(answer) => *answer,
        }
    }
}

/// Who asks, the name their `SimpleX` profile shows, and the bridge.
pub(super) struct Caller {
    name: String,
    shown: String,
    bridge: std::sync::Arc<Bridge<WsTransport>>,
}

impl Caller {
    /// The signed-in person allowed on the route asked, or why not; any
    /// method but GET changes something.
    fn of(api: &web::Data<Api>, req: &HttpRequest) -> Result<Caller, No> {
        let route = req.match_pattern().unwrap_or_default();
        let writes = req.method() != actix_web::http::Method::GET;
        let person = ChatSession::chat_person(api, req, &route, writes)?;
        let bridge = api.super_duper_secure.clone();
        let bridge = bridge.ok_or_else(|| Box::new(Reply::err(StatusCode::NOT_FOUND, "off")))?;
        let shown = match person.display_name().trim() {
            "" => person.name().clone(),
            shown => shown.to_string(),
        };
        Ok(Caller {
            name: person.name().clone(),
            shown,
            bridge,
        })
    }

    /// Runs `op` off the server's threads; answers `{key: value}`, or
    /// the value as it is when `key` is empty.
    async fn run<R, F>(self, key: &str, op: F) -> HttpResponse
    where
        R: serde::Serialize + Send + 'static,
        F: FnOnce(&Bridge<WsTransport>, &str, &str) -> Result<R, Error> + Send + 'static,
    {
        let Caller {
            name,
            shown,
            bridge,
        } = self;
        match web::block(move || op(&bridge, &name, &shown)).await {
            Ok(Ok(value)) if key.is_empty() => HttpResponse::Ok().json(value),
            Ok(Ok(value)) => HttpResponse::Ok().json(json!({ key: value })),
            Ok(Err(e)) => Refusal::of(&e),
            Err(_) => Reply::err(StatusCode::BAD_GATEWAY, "SimpleX error"),
        }
    }
}
