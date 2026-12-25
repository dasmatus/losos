//! `SEARCH` (RFC 5323 basicsearch) on `/remote.php/dav/`, which the phone
//! apps use for their photo and media views and the web app for search.
//!
//! The query and its comparisons are `losos_cloud_core::search`'s.

use crate::cloud::dav::{dav_error, read_body, store_error, Ctx, Resolve};
use crate::cloud::store::{clean_path, parent_of, Entry};
use crate::cloud::xml;
use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
use losos_cloud_core::search::{Row, Searched};
use std::time::UNIX_EPOCH;

pub use losos_cloud_core::search::Query;

impl Searched for Entry {
    fn row(&self) -> Row<'_> {
        Row::build()
            .id(self.id())
            .name(self.name())
            .parent(parent_of(self.path()))
            .mime(self.mime())
            .dir(self.dir())
            .size(self.size())
            .mtime(self.mtime())
            .favorite(self.favorite())
            .done()
    }
}

pub(crate) fn parse(body: &str, login: &str) -> Result<Query, String> {
    let root = xml::parse(body).map_err(|e| e.to_string())?;
    Query::read(&root, login, |path| clean_path(path).ok())
}

/// Run a query over a set of entries.
pub(crate) fn run(q: &Query, entries: Vec<Entry>) -> Vec<Entry> {
    q.run(entries, |text| {
        let date = httpdate::parse_http_date(text).ok()?;
        date.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
    })
}

pub async fn handle(ctx: &Ctx<'_>, body: web::Payload) -> HttpResponse {
    let bytes = match read_body(body, 1 << 20).await {
        Ok(b) => b,
        Err(r) => return *r,
    };
    let q = match parse(&String::from_utf8_lossy(&bytes), ctx.who().login()) {
        Ok(q) => q,
        Err(m) => {
            return dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                &m,
            )
        }
    };
    let entries = match ctx.cloud().store.walk(ctx.who().login(), q.scope()) {
        Ok(e) => e,
        Err(e) => return store_error(&e),
    };
    let hits = run(&q, entries);
    let Resolve::Ok(t) = crate::cloud::dav::resolve(
        &format!(
            "/remote.php/dav/files/{}",
            crate::cloud::util::encode_path(ctx.who().login())
        ),
        ctx.who().login(),
    ) else {
        return HttpResponse::InternalServerError().finish();
    };
    let responses: Vec<_> = hits
        .iter()
        .map(|e| ctx.entry_response(&t, e, q.props()))
        .collect();
    HttpResponse::build(StatusCode::MULTI_STATUS)
        .content_type("application/xml; charset=utf-8")
        .body(xml::multistatus(&responses))
}

#[cfg(test)]
mod tests;
