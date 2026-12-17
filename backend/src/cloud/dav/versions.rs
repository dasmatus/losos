//! `WebDAV`'s view of a file's earlier versions, as the desktop client asks.

use super::{
    depth, method_not_allowed, multistatus, options, parse_request, quoted, serve_file,
    store_error, Ctx, Served, Target,
};
use crate::cloud::store::StoreError;
use crate::cloud::util::{encode_path, http_date, xml_escape};
use crate::cloud::xml::{Name, PropRequest, Response, DAV, NC};
use actix_web::{web, HttpResponse};

// ── Versions ────────────────────────────────────────────────────────────────

pub(super) struct Versions;

impl Versions {
    pub(super) async fn versions(
        ctx: &Ctx<'_>,
        target: &Target,
        method: &str,
        body: web::Payload,
    ) -> HttpResponse {
        let store = &ctx.cloud.store;
        let parts: Vec<&str> = target.rest.split('/').filter(|p| !p.is_empty()).collect();
        match (method, parts.as_slice()) {
            ("PROPFIND", ["versions", id]) => {
                let req = match parse_request(body).await {
                    Ok(r) => r,
                    Err(r) => return *r,
                };
                let Ok(id) = id.parse::<i64>() else {
                    return store_error(&StoreError::NotFound);
                };
                if let Err(e) = store.by_id(&target.owner, id) {
                    return store_error(&e);
                }
                let list = store.versions_of(&target.owner, id);
                let r = Response::collection(format!("{}/versions/{id}/", target.base));
                let mut out = vec![r];
                if depth(ctx.req) != Some(0) {
                    for v in list {
                        let mut r =
                            Response::new(format!("{}/versions/{id}/{}", target.base, v.mtime));
                        let names: Vec<Name> = match &req {
                            PropRequest::Props(n) => n.clone(),
                            _ => vec![
                                Name::new(DAV, "getcontentlength"),
                                Name::new(DAV, "getlastmodified"),
                                Name::new(DAV, "getetag"),
                            ],
                        };
                        for n in names {
                            let value = match (n.ns.as_str(), n.local.as_str()) {
                                (DAV, "getcontentlength") => Some(v.size.to_string()),
                                (DAV, "getlastmodified") => Some(http_date(v.mtime)),
                                (DAV, "getetag") => {
                                    Some(xml_escape(&quoted(&format!("v{id}-{}", v.mtime))))
                                }
                                (NC, "has-preview") => Some("false".into()),
                                (DAV, "resourcetype") | (NC, "version-label") => {
                                    Some(String::new())
                                }
                                _ => None,
                            };
                            match value {
                                Some(val) => r.found.push((n, val)),
                                None => r.missing.push(n),
                            }
                        }
                        out.push(r);
                    }
                }
                multistatus(&out)
            }
            ("GET" | "HEAD", ["versions", id, mtime]) => {
                let (Ok(id), Ok(mtime)) = (id.parse::<i64>(), mtime.parse::<i64>()) else {
                    return store_error(&StoreError::NotFound);
                };
                let e = match store.by_id(&target.owner, id) {
                    Ok(e) => e,
                    Err(e) => return store_error(&e),
                };
                match store.version_path(&target.owner, id, mtime) {
                    Ok(p) => serve_file(
                        ctx.req,
                        &p,
                        Served {
                            name: &e.name,
                            content_type: &e.mime,
                            mtime,
                            download: true,
                            ..Served::default()
                        },
                    ),
                    Err(e) => store_error(&e),
                }
            }
            ("MOVE", ["versions", id, mtime]) => {
                let (Ok(id), Ok(mtime)) = (id.parse::<i64>(), mtime.parse::<i64>()) else {
                    return store_error(&StoreError::NotFound);
                };
                match store.restore_version(&target.owner, id, mtime) {
                    Ok(e) => {
                        ctx.cloud.changed(&target.owner, &e);
                        HttpResponse::NoContent().finish()
                    }
                    Err(e) => store_error(&e),
                }
            }
            ("PROPFIND", _) => {
                let r =
                    Response::collection(format!("{}/{}", target.base, encode_path(&target.rest)));
                multistatus(&[r])
            }
            ("OPTIONS", _) => options(),
            _ => method_not_allowed(),
        }
    }
}
