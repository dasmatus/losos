//! The calendar's routes: the public feeds and `/cloud/api/calendar/…`.

use super::{feed, CalendarError, Result};
use crate::cloud::auth::Who;
use crate::cloud::util::sha1_hex;
use crate::cloud::Cloud;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;

mod calendars;
mod events;

/// One request under `/cloud/api/calendar`, as each group of routes sees it.
struct Call<'a> {
    req: &'a HttpRequest,
    cloud: &'a std::sync::Arc<Cloud>,
    login: String,
}

pub struct Routes;

impl Routes {
    fn refused(error: &CalendarError) -> HttpResponse {
        let status = error.status();
        if status.is_server_error() && status != StatusCode::BAD_GATEWAY {
            tracing::warn!(error = %error, "calendar");
        }
        HttpResponse::build(status).json(json!({ "error": error.to_string() }))
    }

    fn answer_json<T: Serialize>(result: Result<T>) -> HttpResponse {
        match result {
            Ok(v) => HttpResponse::Ok()
                .insert_header(("Cache-Control", "no-store"))
                .json(v),
            Err(e) => Routes::refused(&e),
        }
    }

    fn query(req: &HttpRequest) -> HashMap<String, String> {
        url::form_urlencoded::parse(req.query_string().as_bytes())
            .into_owned()
            .collect()
    }

    fn json_body<T: serde::de::DeserializeOwned>(raw: &[u8]) -> Result<T> {
        serde_json::from_slice(raw)
            .map_err(|e| CalendarError::Bad(format!("the body is not what was expected: {e}")))
    }

    /// A blocking piece of work (a feed read) off the server's threads.
    async fn blocking<T: Send + 'static>(
        work: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<T> {
        web::block(work)
            .await
            .unwrap_or_else(|_| Err(CalendarError::Feed("the read was cut short".into())))
    }

    /// The public feed of a published calendar: `/cloud/feed/<token>.ics`.
    pub fn public(cloud: &Cloud, method: &str, path: &str) -> Option<HttpResponse> {
        let token = path.strip_prefix("/cloud/feed/")?.strip_suffix(".ics")?;
        if method != "GET" && method != "HEAD" {
            return Some(HttpResponse::MethodNotAllowed().finish());
        }
        Some(match feed(&cloud.store, token) {
            Ok(text) => {
                let etag = format!("\"{}\"", sha1_hex(text.as_bytes()));
                let mut b = HttpResponse::Ok();
                b.content_type("text/calendar; charset=utf-8")
                    .insert_header(("ETag", etag))
                    .insert_header(("Cache-Control", "private, max-age=300"))
                    .insert_header(("X-Content-Type-Options", "nosniff"))
                    .insert_header(("Content-Disposition", "inline; filename=\"calendar.ics\""));
                if method == "HEAD" {
                    b.finish()
                } else {
                    b.body(text)
                }
            }
            Err(_) => HttpResponse::NotFound().finish(),
        })
    }
}

// The calls under `/cloud/api/calendar`:
//
//   GET    /calendar/calendars                {"calendars": [...]}
//   POST   /calendar/calendars                {name, color}: a new one
//   PUT    /calendar/calendars/<uri>          {name?, color?, refresh?}
//   DELETE /calendar/calendars/<uri>
//   POST   /calendar/calendars/<uri>/publish  its feed address, made
//   DELETE /calendar/calendars/<uri>/publish  and taken back
//   POST   /calendar/calendars/<uri>/refresh  a subscription, read now
//   POST   /calendar/subscriptions            {url, name?, color?, refresh?}
//   POST   /calendar/import?calendar=&name=   an .ics, into one or a new one
//   GET    /calendar/events?from=&to=         occurrences, days
//   POST   /calendar/events                   {calendar, ...fields}
//   GET    /calendar/events/<id>              one, as it repeats
//   PUT    /calendar/events/<id>              ?ifMatch=<its ETag>
//   DELETE /calendar/events/<id>?occurrence=  all of it, or one occurrence
//   GET    /calendar/events/<id>/invite       METHOD:REQUEST, to mail
//   POST   /calendar/invitations/read?email=  an .ics: what it asks
//   POST   /calendar/invitations/answer       {ics, email, status}
//   POST   /calendar/invitations/apply        a reply or cancellation
impl Routes {
    /// One call under `/cloud/api/calendar`. `rest` is what follows it.
    pub async fn api(
        req: &HttpRequest,
        cloud: &std::sync::Arc<Cloud>,
        who: &Who,
        rest: &[&str],
        body: web::Payload,
    ) -> HttpResponse {
        let call = Call {
            req,
            cloud,
            login: who.login().clone(),
        };
        let body = match call.calendars(rest, body).await {
            Ok(r) => return r,
            Err(b) => b,
        };
        match call.events(rest, body).await {
            Ok(r) => r,
            Err(_) => crate::cloud::api::error(StatusCode::NOT_FOUND, "notFound", "no such call"),
        }
    }
}
