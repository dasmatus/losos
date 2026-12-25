//! What the caller shares with one other person: the rooms both are in and
//! the mail between them, for the card a person's name opens.

use crate::http::asked::Asked;
use crate::http::chat::session::ChatSession;
use crate::http::gate::Gate;
use crate::http::mail::person::MailPerson;
use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_people_core::person::Listed;
use serde_json::json;

use crate::people::Person;

use super::Api;

pub(super) struct Together;

impl Together {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/chat/rooms", web::get().to(Together::rooms))
            .route("/api/mail/with", web::get().to(Together::mail));
    }

    /// The person `name` names, if this box knows them.
    fn neighbour(api: &Api, name: &str) -> Option<String> {
        let everyone = api.people.list().ok()?;
        let mut names = everyone.iter().map(Listed::name);
        names.find(|known| *known == name).cloned()
    }

    /// `GET /api/chat/rooms?with=<name>`: the rooms the caller and that
    /// person are both in. Names and times only, never what was said.
    async fn rooms(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let caller = match ChatSession::chat_person(&api, &req, "/api/chat/rooms", false) {
            Ok(person) => person.name().clone(),
            Err(refused) => return *refused,
        };
        let asked = Asked::query_map(&req).remove("with").unwrap_or_default();
        let found = web::block(move || {
            let other = Together::neighbour(&api, &asked).filter(|name| *name != caller);
            other.map(|name| api.chat.shared_rooms(&caller, &name))
        });
        match found.await {
            Ok(Some(Ok(rooms))) => HttpResponse::Ok().json(json!({ "rooms": rooms })),
            Ok(Some(Err(why))) => ChatSession::chat_refused(&why),
            Ok(None) => HttpResponse::Ok().json(json!({ "rooms": [] })),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// `GET /api/mail/with?person=<name>` or `?address=<address>`: the
    /// newest mail between the caller and them, from the caller's mailbox.
    async fn mail(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        let caller = match Together::mailbox(&api, &req) {
            Ok(person) => person,
            Err(refused) => return *refused,
        };
        let mut asked = Asked::query_map(&req);
        let address = asked.remove("address").or_else(|| {
            let name = Together::neighbour(&api, asked.get("person")?)?;
            api.mail.address(&name)
        });
        let Some(address) = address else {
            return Reply::err(StatusCode::BAD_REQUEST, "mail with whom?");
        };
        let found = web::block(move || {
            let messages = api.mail.between(&caller, &address)?;
            Ok(json!({ "address": address, "messages": messages }))
        });
        match found.await {
            Ok(Ok(shared)) => HttpResponse::Ok().json(shared),
            Ok(Err(why)) => MailPerson::mail_refused(&why),
            Err(_) => HttpResponse::ServiceUnavailable().finish(),
        }
    }

    /// Whose mailbox the question is about: the caller's.
    fn mailbox(api: &Api, req: &HttpRequest) -> Result<Person, Box<HttpResponse>> {
        let who = Gate::gate_at(api, req, "/api/mail/with", None, false)?;
        MailPerson::mail_person(api, &who).cloned()
    }
}
