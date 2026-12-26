//! The routes that change something: groups, invitations, links, sending.

use crate::http::reply::Reply;
use actix_web::error::InternalError;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use super::{Api, Caller, Refusal, SecureChat};

/// The body a write route takes, as its refusals name it.
#[derive(Clone, Copy)]
pub(super) enum Shape {
    Group,
    Connect,
    Send,
}

/// The most bytes a write body may carry: a full message, escaped.
#[repr(u32)]
enum Body {
    MostBytes = 65536,
}

impl Shape {
    fn text(self) -> &'static str {
        match self {
            Shape::Group => r#"{"name": "..."}"#,
            Shape::Connect => r#"{"link": "..."}"#,
            Shape::Send => r#"{"kind": "contact"|"group", "id": i64, "text": str}"#,
        }
    }

    /// Typed bodies only, capped, and refused with the shape named.
    pub(super) fn config(self) -> web::JsonConfig {
        web::JsonConfig::default()
            .limit(Body::MostBytes as usize)
            .error_handler(move |e, _| {
                let answer = Reply::err(
                    StatusCode::BAD_REQUEST,
                    &format!("body must be JSON: {}", self.text()),
                );
                InternalError::from_response(e, answer).into()
            })
    }
}

/// `{"name"}` for a new group.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GroupBody {
    name: String,
}

/// `{"link"}` to connect through.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectBody {
    link: String,
}

/// `{"kind", "id", "text"}` for one message.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SendBody {
    kind: String,
    id: i64,
    text: String,
}

impl SecureChat {
    /// `POST …/group` `{"name"}`: a new group and the link to join it.
    pub(super) async fn group(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<GroupBody>,
    ) -> HttpResponse {
        let group = body.into_inner().name;
        match Caller::of(&api, &req) {
            Ok(c) => {
                c.run("", move |b, name, shown| {
                    let (id, link) = b.create_group(name, shown, &group)?;
                    Ok(json!({ "id": id, "link": link }))
                })
                .await
            }
            Err(answer) => *answer,
        }
    }

    /// `POST …/invite`: a fresh one-time invitation link.
    pub(super) async fn invite(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        match Caller::of(&api, &req) {
            Ok(c) => {
                c.run("link", crate::super_duper_secure::Bridge::invite)
                    .await
            }
            Err(answer) => *answer,
        }
    }

    /// `POST …/connect` `{"link"}`: an invitation, address or group link.
    pub(super) async fn connect(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<ConnectBody>,
    ) -> HttpResponse {
        let link = body.into_inner().link;
        match Caller::of(&api, &req) {
            Ok(c) => {
                c.run("ok", move |b, name, shown| {
                    b.connect(name, shown, &link).map(|()| true)
                })
                .await
            }
            Err(answer) => *answer,
        }
    }

    /// `POST …/send` `{"kind", "id", "text"}`: one message.
    pub(super) async fn send(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Json<SendBody>,
    ) -> HttpResponse {
        let SendBody { kind, id, text } = body.into_inner();
        let made = Caller::of(&api, &req).and_then(|c| {
            let chat = Refusal::chat(Some(&kind), Some(id))?;
            Ok((c, chat, text))
        });
        match made {
            Ok((c, chat, text)) => {
                c.run("message", move |b, name, shown| {
                    b.send(name, shown, chat, &text)
                })
                .await
            }
            Err(answer) => *answer,
        }
    }
}
