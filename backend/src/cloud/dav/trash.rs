//! The trash bin over `WebDAV`: list, download, restore and purge.

use super::{
    depth, destination, method_not_allowed, multistatus, options, parse_request, quoted,
    serve_file, store_error, Ctx, Served, Space, Target,
};
use crate::cloud::store::mime_for;
use crate::cloud::util::{encode_path, http_date, xml_escape};
use crate::cloud::xml::{Name, PropRequest, Response, DAV, NC, OC};
use actix_web::{web, HttpResponse};

// ── Trash bin ───────────────────────────────────────────────────────────────

pub(super) struct Trash;

impl Trash {
    pub(super) async fn trash(
        ctx: &Ctx<'_>,
        target: &Target,
        method: &str,
        body: web::Payload,
    ) -> HttpResponse {
        let store = &ctx.cloud.store;
        let mut parts = target.rest.splitn(2, '/');
        let area = parts.next().unwrap_or_default();
        let item = parts.next().unwrap_or_default();
        match (method, area, item) {
            ("PROPFIND", _, _) => Trash::listing(ctx, target, area, item, body).await,
            ("GET" | "HEAD", "trash", stored) if !stored.is_empty() && !stored.contains('/') => {
                match store.trashed_by_stored(&target.owner, stored) {
                    Ok(i) if !i.dir => serve_file(
                        ctx.req,
                        &store.trash_disk_path(&target.owner, &i),
                        Served {
                            name: &i.name,
                            content_type: &mime_for(&i.name, false),
                            mtime: i.deleted,
                            download: true,
                            ..Served::default()
                        },
                    ),
                    Ok(_) => method_not_allowed(),
                    Err(e) => store_error(&e),
                }
            }
            ("MOVE", "trash", stored) if !stored.is_empty() && !stored.contains('/') => {
                let d = match destination(ctx, Space::Trash) {
                    Ok(d) => d,
                    Err(r) => return *r,
                };
                if !d.rest.starts_with("restore") {
                    return method_not_allowed();
                }
                let i = match store.trashed_by_stored(&target.owner, stored) {
                    Ok(i) => i,
                    Err(e) => return store_error(&e),
                };
                match store.restore(&target.owner, i.id, None) {
                    Ok(e) => {
                        ctx.cloud.changed(&target.owner, &e);
                        HttpResponse::Created().finish()
                    }
                    Err(e) => store_error(&e),
                }
            }
            ("DELETE", "trash", "") => match store.empty_trash(&target.owner) {
                Ok(_) => HttpResponse::NoContent().finish(),
                Err(e) => store_error(&e),
            },
            ("DELETE", "trash", stored) if !stored.contains('/') => {
                match store.trashed_by_stored(&target.owner, stored) {
                    Ok(i) => match store.purge(&target.owner, i.id) {
                        Ok(()) => HttpResponse::NoContent().finish(),
                        Err(e) => store_error(&e),
                    },
                    Err(e) => store_error(&e),
                }
            }
            ("OPTIONS", _, _) => options(),
            _ => method_not_allowed(),
        }
    }

    /// PROPFIND in the trash: the bin, its two areas, and each item.
    async fn listing(
        ctx: &Ctx<'_>,
        target: &Target,
        area: &str,
        item: &str,
        body: web::Payload,
    ) -> HttpResponse {
        let store = &ctx.cloud.store;
        match (area, item) {
            ("", _) => {
                let r = Response::collection(format!("{}/", target.base));
                let mut out = vec![r];
                if depth(ctx.req) != Some(0) {
                    for a in ["trash", "restore"] {
                        let r = Response::collection(format!("{}/{a}/", target.base));
                        out.push(r);
                    }
                }
                multistatus(&out)
            }
            ("trash", "") => {
                let req = match parse_request(body).await {
                    Ok(r) => r,
                    Err(r) => return *r,
                };
                let items = match store.trash(&target.owner) {
                    Ok(i) => i,
                    Err(e) => return store_error(&e),
                };
                let r = Response::collection(format!("{}/trash/", target.base));
                let mut out = vec![r];
                if depth(ctx.req) != Some(0) {
                    for i in &items {
                        out.push(Trash::trash_response(target, i, &req));
                    }
                }
                multistatus(&out)
            }
            ("trash", stored) => {
                let req = match parse_request(body).await {
                    Ok(r) => r,
                    Err(r) => return *r,
                };
                match store.trashed_by_stored(&target.owner, stored) {
                    Ok(i) => multistatus(&[Trash::trash_response(target, &i, &req)]),
                    Err(e) => store_error(&e),
                }
            }
            ("restore", _) => {
                let r = Response::collection(format!("{}/restore/", target.base));
                multistatus(&[r])
            }
            _ => method_not_allowed(),
        }
    }

    fn trash_response(
        target: &Target,
        i: &crate::cloud::store::Trashed,
        req: &PropRequest,
    ) -> Response {
        let mut r = Response::new(format!(
            "{}/trash/{}{}",
            target.base,
            encode_path(&i.stored),
            if i.dir { "/" } else { "" }
        ));
        let value = |n: &Name| -> Option<String> {
            match (n.ns.as_str(), n.local.as_str()) {
                (DAV, "resourcetype") => Some(if i.dir {
                    "<d:collection/>".into()
                } else {
                    String::new()
                }),
                (DAV, "getcontentlength") if !i.dir => Some(i.size.to_string()),
                (DAV, "getcontenttype") if !i.dir => Some(xml_escape(&mime_for(&i.name, false))),
                (DAV, "getlastmodified") => Some(http_date(i.deleted)),
                (DAV, "getetag") => Some(xml_escape(&quoted(&format!("t{}", i.id)))),
                (DAV, "displayname") | (NC, "trashbin-filename") => Some(xml_escape(&i.name)),
                (OC, "size") => Some(i.size.to_string()),
                (OC, "fileid" | "id") => Some(i.id.to_string()),
                (OC, "permissions") => Some("GD".into()),
                (NC, "trashbin-original-location") => Some(xml_escape(&i.original)),
                (NC, "trashbin-deletion-time") => Some(i.deleted.to_string()),
                (NC, "has-preview") => Some("false".into()),
                _ => None,
            }
        };
        let names: Vec<Name> = match req {
            PropRequest::Props(n) => n.clone(),
            _ => [
                (DAV, "resourcetype"),
                (DAV, "getcontentlength"),
                (DAV, "getlastmodified"),
                (NC, "trashbin-filename"),
                (NC, "trashbin-original-location"),
                (NC, "trashbin-deletion-time"),
            ]
            .iter()
            .map(|(ns, l)| Name::new(ns, l))
            .collect(),
        };
        for n in names {
            match value(&n) {
                Some(v) => r.found.push((n, v)),
                None => r.missing.push(n),
            }
        }
        r
    }
}
