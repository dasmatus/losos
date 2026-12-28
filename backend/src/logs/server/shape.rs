//! How the common log reader's types meet actix's and the pane's.

use super::Reader;
use actix_web::http::header;
use actix_web::{HttpRequest, HttpResponse};
use losos_logs::{Entry, Reply, Request};
use losos_page::logs::{Filter, Line};

impl Reader {
    /// `req` as the common reader reads it.
    pub(super) fn request_of(req: &HttpRequest) -> Request {
        Self::headers_of(req)
            .iter()
            .fold(Request::new(req.query_string()), |r, (name, value)| {
                r.with_header(name, value)
            })
    }

    /// The headers of `req` that are text.
    pub(in crate::logs) fn headers_of(req: &HttpRequest) -> Vec<(String, String)> {
        req.headers()
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
            .collect()
    }

    /// `reply` as actix sends it.
    pub(super) fn respond(reply: Reply) -> HttpResponse {
        let status = actix_web::http::StatusCode::from_u16(reply.status)
            .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
        let mut b = HttpResponse::build(status);
        if reply.no_store {
            b.insert_header((header::CACHE_CONTROL, "no-store"))
                .insert_header(("x-content-type-options", "nosniff"));
        }
        if let Some(kind) = reply.content_type {
            b.content_type(kind);
        }
        if let Some(name) = reply.attachment {
            b.insert_header((
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ));
        }
        b.body(reply.body)
    }

    /// The common reader's filter as the pane draws it.
    pub(super) fn shown(filter: &losos_logs::Filter) -> Filter {
        Filter::build()
            .unit(filter.unit.clone())
            .priority(filter.priority)
            .span(filter.span.clone())
            .text(filter.text.clone())
            .follow(filter.follow)
            .done()
    }

    /// An entry as the pane draws it, in the box's own time zone.
    pub(super) fn line(entry: &Entry) -> Line {
        let at = entry.stamp();
        Line::build()
            .date(at.date)
            .time(at.time)
            .stamp(at.rfc3339)
            .unit(entry.unit.clone())
            .pid(entry.pid)
            .priority(entry.priority)
            .message(entry.message.clone())
            .done()
    }
}
