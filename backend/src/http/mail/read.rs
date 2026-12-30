//! Reading mail.

use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::mail::write::MailWrite;
use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Reading mail.
pub(in crate::http) struct MailRead;

impl MailRead {
    /// `GET /api/mail`: the person's address, their folders, and the people
    /// on this box to write to. 404 when mail is not live here: off, or the box
    /// not sharing its storage, in which case the page does not exist either.
    pub(in crate::http) async fn get_mail(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail", false, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let people = api.people.list().unwrap_or_default();
            match api.mail.mailboxes(person) {
                Ok(mailboxes) => HttpResponse::Ok().json(serde_json::json!({
                    "address": api.mail.address(person.name()),
                    "name": person.display_name(),
                    "mailboxes": mailboxes,
                    "people": api.mail.neighbours(&people),
                })),
                Err(r) => MailPerson::mail_refused(&r),
            }
        })
        .await
    }

    /// `GET /api/mail/messages?mailbox=<id>&q=<words>&position=<n>`: a page.
    pub(in crate::http) async fn get_mail_messages(
        api: web::Data<Api>,
        req: HttpRequest,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages", false, |who| {
            let person = match MailPerson::mail_person(&api, who) {
                Ok(p) => p,
                Err(resp) => return *resp,
            };
            let query = web::Query::<std::collections::HashMap<String, String>>::from_query(
                req.query_string(),
            )
            .map_or_default(web::Query::into_inner);
            let Some(mailbox) = query.get("mailbox") else {
                return Reply::err(StatusCode::BAD_REQUEST, "which folder?");
            };
            let position = query
                .get("position")
                .and_then(|p| p.parse().ok())
                .unwrap_or(0);
            match api.mail.list(
                person,
                mailbox,
                query.get("q").map(String::as_str),
                position,
            ) {
                Ok(page) => HttpResponse::Ok().json(page),
                Err(r) => MailPerson::mail_refused(&r),
            }
        })
        .await
    }

    /// `GET /api/mail/messages/{id}`: open a message, which marks it read,
    /// unless the LosOS companion opened it for an AI tool.
    pub(in crate::http) async fn get_mail_message(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages", false, |who| {
            match MailPerson::mail_person(&api, who)
                .and_then(|p| MailPerson::not_held(&api, p, &path))
                .map(|p| {
                    let by_person = !matches!(who, Principal::Companion(_));
                    let m = api.mail.message(p, &path, by_person);
                    if let (Ok(m), Some(keys), true) = (&m, &api.mail_keys, by_person) {
                        MailWrite::learn_autocrypt(&api, keys, p, m);
                    }
                    m
                }) {
                Ok(Ok(m)) => HttpResponse::Ok().json(m),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }
}
