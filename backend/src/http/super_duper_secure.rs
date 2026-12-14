//! Super duper secure messaging's routes: a signed-in person's own SimpleX
//! profile. Every route answers 404 `off` while the mode is off.

#![forbid(unsafe_code)]

use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use super::{chat_person, err, Api};
use crate::super_duper_secure::{Bridge, Error, WsTransport};

mod refusal;
mod writes;

use refusal::Refusal;

/// An answer other than the one asked for, boxed: it is large.
type No = Box<HttpResponse>;

/// One route of the mode.
#[derive(Clone, Copy)]
enum Route {
    State,
    Contacts,
    Chats,
    Messages,
    Group,
    Invite,
    Connect,
    Send,
}

impl Route {
    /// Where the route is served, and the name `sections.json` knows.
    fn path(self) -> &'static str {
        match self {
            Route::State => "/api/chat/super-duper-secure",
            Route::Contacts => "/api/chat/super-duper-secure/contacts",
            Route::Chats => "/api/chat/super-duper-secure/chats",
            Route::Messages => "/api/chat/super-duper-secure/messages",
            Route::Group => "/api/chat/super-duper-secure/group",
            Route::Invite => "/api/chat/super-duper-secure/invite",
            Route::Connect => "/api/chat/super-duper-secure/connect",
            Route::Send => "/api/chat/super-duper-secure/send",
        }
    }

    /// Whether the route changes something.
    fn writes(self) -> bool {
        matches!(
            self,
            Route::Group | Route::Invite | Route::Connect | Route::Send
        )
    }
}

/// The mode's handlers, registered by [`SecureChat::routes`].
pub(super) struct SecureChat;

impl SecureChat {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(Route::State.path(), web::get().to(SecureChat::state))
            .route(Route::Contacts.path(), web::get().to(SecureChat::contacts))
            .route(Route::Chats.path(), web::get().to(SecureChat::chats))
            .route(Route::Messages.path(), web::get().to(SecureChat::messages))
            .route(Route::Group.path(), web::post().to(SecureChat::group))
            .route(Route::Invite.path(), web::post().to(SecureChat::invite))
            .route(Route::Connect.path(), web::post().to(SecureChat::connect))
            .route(Route::Send.path(), web::post().to(SecureChat::send));
    }

    /// `GET`: the mode is on; `suggestions` when those are on too.
    async fn state(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        if let Err(answer) = Caller::of(&api, &req, Route::State) {
            return *answer;
        }
        let suggestions =
            std::env::var("LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS").as_deref() == Ok("1");
        HttpResponse::Ok().json(json!({ "on": true, "suggestions": suggestions }))
    }

    /// `GET …/contacts`: the person's own SimpleX contacts.
    async fn contacts(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        match Caller::of(&api, &req, Route::Contacts) {
            Ok(c) => {
                c.run("contacts", |b, name, shown| b.contacts(name, shown))
                    .await
            }
            Err(answer) => *answer,
        }
    }

    /// `GET …/chats`: the person's own contacts and groups.
    async fn chats(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        match Caller::of(&api, &req, Route::Chats) {
            Ok(c) => c.run("chats", |b, name, shown| b.chats(name, shown)).await,
            Err(answer) => *answer,
        }
    }

    /// `GET …/messages?kind=contact|group&id=<id>[&after=<itemId>]`.
    async fn messages(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let made = Caller::of(&api, &req, Route::Messages).and_then(|c| {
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

/// Who asks, the name their SimpleX profile shows, and the bridge.
pub(super) struct Caller {
    name: String,
    shown: String,
    bridge: std::sync::Arc<Bridge<WsTransport>>,
}

impl Caller {
    /// The signed-in person allowed on `route`, or why not.
    fn of(api: &web::Data<Api>, req: &HttpRequest, route: Route) -> Result<Caller, No> {
        let person = chat_person(api, req, route.path(), route.writes())?;
        let bridge = api.super_duper_secure.clone();
        let bridge = bridge.ok_or_else(|| Box::new(err(StatusCode::NOT_FOUND, "off")))?;
        let shown = match person.display_name.trim() {
            "" => person.name.clone(),
            shown => shown.to_string(),
        };
        Ok(Caller {
            name: person.name.clone(),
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
            Ok(Err(e)) => e.answer(),
            Err(_) => err(StatusCode::BAD_GATEWAY, "SimpleX error"),
        }
    }
}
