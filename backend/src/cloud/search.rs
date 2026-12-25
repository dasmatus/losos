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
        Row {
            id: self.id,
            name: &self.name,
            parent: parent_of(&self.path),
            mime: &self.mime,
            dir: self.dir,
            size: self.size,
            mtime: self.mtime,
            favorite: self.favorite,
        }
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
    let q = match parse(&String::from_utf8_lossy(&bytes), &ctx.who.login) {
        Ok(q) => q,
        Err(m) => {
            return dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                &m,
            )
        }
    };
    let entries = match ctx.cloud.store.walk(&ctx.who.login, &q.scope) {
        Ok(e) => e,
        Err(e) => return store_error(&e),
    };
    let hits = run(&q, entries);
    let Resolve::Ok(t) = crate::cloud::dav::resolve(
        &format!(
            "/remote.php/dav/files/{}",
            crate::cloud::util::encode_path(&ctx.who.login)
        ),
        &ctx.who.login,
    ) else {
        return HttpResponse::InternalServerError().finish();
    };
    let responses: Vec<_> = hits
        .iter()
        .map(|e| ctx.entry_response(&t, e, &q.props))
        .collect();
    HttpResponse::build(StatusCode::MULTI_STATUS)
        .content_type("application/xml; charset=utf-8")
        .body(xml::multistatus(&responses))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, content_type: &str, mtime: i64, dir: bool) -> Entry {
        Entry {
            id: mtime,
            owner: "alice".into(),
            path: format!("Photos/{name}"),
            name: name.into(),
            dir,
            size: 10,
            mtime,
            etag: "e".into(),
            mime: content_type.into(),
            checksum: None,
            favorite: false,
        }
    }

    const MEDIA: &str = r#"<?xml version="1.0"?>
<d:searchrequest xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns" xmlns:nc="http://losos.cloud/ns">
 <d:basicsearch>
  <d:select><d:prop><d:displayname/><oc:fileid/></d:prop></d:select>
  <d:from><d:scope><d:href>/files/alice</d:href><d:depth>infinity</d:depth></d:scope></d:from>
  <d:where><d:and>
    <d:or>
      <d:like><d:prop><d:getcontenttype/></d:prop><d:literal>image/%</d:literal></d:like>
      <d:like><d:prop><d:getcontenttype/></d:prop><d:literal>video/%</d:literal></d:like>
    </d:or>
    <d:gt><d:prop><d:getlastmodified/></d:prop><d:literal>100</d:literal></d:gt>
  </d:and></d:where>
  <d:orderby><d:order><d:prop><d:getlastmodified/></d:prop><d:descending/></d:order></d:orderby>
  <d:limit><d:nresults>2</d:nresults></d:limit>
 </d:basicsearch>
</d:searchrequest>"#;

    #[test]
    fn the_phone_apps_media_search() {
        let q = parse(MEDIA, "alice").unwrap();
        assert_eq!(q.limit, 2);
        let hits = run(
            &q,
            vec![
                entry("a.jpg", "image/jpeg", 300, false),
                entry("b.mp4", "video/mp4", 400, false),
                entry("old.jpg", "image/jpeg", 50, false),
                entry("c.txt", "text/plain", 500, false),
                entry("d.png", "image/png", 200, false),
            ],
        );
        let names: Vec<&str> = hits.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["b.mp4", "a.jpg"]);
    }

    #[test]
    fn another_persons_scope_is_refused() {
        assert!(parse(MEDIA, "bob").is_err());
    }
}
