//! Events, and invitations in and out.

use super::super::{
    answer, apply, delete, get, invite, occurrences, read_invitation, save, CalendarError,
    MAX_FILE_BYTES, MAX_JSON,
};
use super::{Call, Routes};
use crate::cloud::dav::read_body;
use actix_web::{web, HttpResponse};
use serde_json::json;

impl Call<'_> {
    /// Events and the invitations they send and receive.
    pub(super) async fn events(
        &self,
        rest: &[&str],
        body: web::Payload,
    ) -> std::result::Result<HttpResponse, web::Payload> {
        let (req, cloud, login) = (self.req, self.cloud, self.login.clone());
        let store = &cloud.store;
        Ok(match (req.method().as_str(), rest) {
            ("GET", ["events"]) => {
                let q = Routes::query(req);
                let from = q.get("from").map_or("", String::as_str);
                let to = q.get("to").map_or("", String::as_str);
                Routes::answer_json(
                    occurrences(store, &login, from, to).map(|e| json!({ "events": e })),
                )
            }
            ("POST", ["events"]) => match read_body(body, MAX_JSON).await {
                Ok(b) => Routes::answer_json(
                    Routes::json_body(&b).and_then(|s| save(store, &login, None, &s, None)),
                ),
                Err(r) => *r,
            },
            ("GET", ["events", id]) => match get(store, &login, id) {
                Ok(v) => HttpResponse::Ok()
                    .insert_header(("Cache-Control", "no-store"))
                    .insert_header(("ETag", v.etag.clone()))
                    .json(v),
                Err(e) => Routes::refused(&e),
            },
            ("PUT", ["events", id]) => {
                let if_match = req
                    .headers()
                    .get("if-match")
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned);
                match read_body(body, MAX_JSON).await {
                    Ok(b) => Routes::answer_json(
                        Routes::json_body(&b)
                            .and_then(|s| save(store, &login, Some(id), &s, if_match.as_deref())),
                    ),
                    Err(r) => *r,
                }
            }
            ("DELETE", ["events", id]) => {
                let q = Routes::query(req);
                Routes::answer_json(
                    delete(store, &login, id, q.get("occurrence").map(String::as_str))
                        .map(|()| json!({ "removed": id })),
                )
            }
            ("GET", ["events", id, "invite"]) => match invite(store, &login, id) {
                Ok(text) => HttpResponse::Ok()
                    .content_type("text/calendar; charset=utf-8; method=REQUEST")
                    .insert_header(("Cache-Control", "no-store"))
                    .body(text),
                Err(e) => Routes::refused(&e),
            },
            ("POST", ["invitations", "read"]) => match read_body(body, MAX_FILE_BYTES).await {
                Ok(b) => {
                    let q = Routes::query(req);
                    let email = q.get("email").cloned().unwrap_or_default();
                    Routes::answer_json(
                        std::str::from_utf8(&b)
                            .map_err(|_| CalendarError::Bad("the attachment is not text".into()))
                            .and_then(|t| read_invitation(store, &login, t, &email)),
                    )
                }
                Err(r) => *r,
            },
            ("POST", ["invitations", "answer"]) => match read_body(body, MAX_FILE_BYTES).await {
                Ok(b) => Routes::answer_json(
                    Routes::json_body(&b).and_then(|a| answer(store, &login, &a)),
                ),
                Err(r) => *r,
            },
            ("POST", ["invitations", "apply"]) => match read_body(body, MAX_FILE_BYTES).await {
                Ok(b) => Routes::answer_json(
                    std::str::from_utf8(&b)
                        .map_err(|_| CalendarError::Bad("the attachment is not text".into()))
                        .and_then(|t| apply(store, &login, t)),
                ),
                Err(r) => *r,
            },
            _ => return Err(body),
        })
    }
}
