//! The routes that change something: groups, invitations, links, sending.

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};

use super::{Api, Caller, Refusal, Route, SecureChat};

/// The body a write route takes, as its refusals name it.
#[derive(Clone, Copy)]
enum Shape {
    Group,
    Connect,
    Send,
}

impl Shape {
    fn text(self) -> &'static str {
        match self {
            Shape::Group => r#"{"name": "..."}"#,
            Shape::Connect => r#"{"link": "..."}"#,
            Shape::Send => r#"{"kind": "contact"|"group", "id": i64, "text": str}"#,
        }
    }

    /// The string field `key` of the body.
    fn field(self, bytes: &[u8], key: &str) -> Result<String, super::No> {
        let doc = Refusal::object(bytes, self.text())?;
        let value = doc.get(key).and_then(Value::as_str).map(str::to_string);
        value.ok_or_else(|| Refusal::bad(&format!("body must be JSON: {}", self.text())))
    }
}

impl SecureChat {
    /// `POST …/group` `{"name"}`: a new group and the link to join it.
    pub(super) async fn group(
        api: web::Data<Api>,
        req: HttpRequest,
        bytes: web::Bytes,
    ) -> HttpResponse {
        let made = Caller::of(&api, &req, Route::Group)
            .and_then(|c| Ok((c, Shape::Group.field(&bytes, "name")?)));
        match made {
            Ok((c, group)) => {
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
        match Caller::of(&api, &req, Route::Invite) {
            Ok(c) => c.run("link", |b, name, shown| b.invite(name, shown)).await,
            Err(answer) => *answer,
        }
    }

    /// `POST …/connect` `{"link"}`: an invitation, address or group link.
    pub(super) async fn connect(
        api: web::Data<Api>,
        req: HttpRequest,
        bytes: web::Bytes,
    ) -> HttpResponse {
        let made = Caller::of(&api, &req, Route::Connect)
            .and_then(|c| Ok((c, Shape::Connect.field(&bytes, "link")?)));
        match made {
            Ok((c, link)) => {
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
        bytes: web::Bytes,
    ) -> HttpResponse {
        let made = Caller::of(&api, &req, Route::Send).and_then(|c| {
            let doc = Refusal::object(&bytes, Shape::Send.text())?;
            let kind = doc.get("kind").and_then(Value::as_str);
            let chat = Refusal::chat(kind, doc.get("id").and_then(Value::as_i64))?;
            let text = Shape::Send.field(&bytes, "text")?;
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
