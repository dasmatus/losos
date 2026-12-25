//! The trash bin over `WebDAV`: list, download, restore and purge.

use super::{
    depth, destination, method_not_allowed, multistatus, options, parse_request, serve_file,
    store_error, Ctx, Served, Space, Target,
};
use crate::cloud::store::{mime_for, Trashed};
use crate::cloud::xml::{PropRequest, Response};
use actix_web::{web, HttpResponse};
use losos_cloud_core::dav::{Discarded, TrashAsk, TrashList};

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
        match TrashAsk::of(method, &target.rest) {
            TrashAsk::List(list) => Trash::listing(ctx, target, list, body).await,
            TrashAsk::Download(stored) => match store.trashed_by_stored(&target.owner, stored) {
                Ok(i) if !i.dir() => serve_file(
                    ctx.req,
                    &store.trash_disk_path(&target.owner, &i),
                    Served::default()
                        .with_name(i.name())
                        .with_content_type(&mime_for(i.name(), false))
                        .with_mtime(i.deleted())
                        .with_download(true),
                ),
                Ok(_) => method_not_allowed(),
                Err(e) => store_error(&e),
            },
            TrashAsk::Restore(stored) => {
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
                match store.restore(&target.owner, i.id(), None) {
                    Ok(e) => {
                        ctx.cloud.changed(&target.owner, &e);
                        HttpResponse::Created().finish()
                    }
                    Err(e) => store_error(&e),
                }
            }
            TrashAsk::Empty => match store.empty_trash(&target.owner) {
                Ok(_) => HttpResponse::NoContent().finish(),
                Err(e) => store_error(&e),
            },
            TrashAsk::Purge(stored) => match store.trashed_by_stored(&target.owner, stored) {
                Ok(i) => match store.purge(&target.owner, i.id()) {
                    Ok(()) => HttpResponse::NoContent().finish(),
                    Err(e) => store_error(&e),
                },
                Err(e) => store_error(&e),
            },
            TrashAsk::Options => options(),
            TrashAsk::Refused => method_not_allowed(),
        }
    }

    /// PROPFIND in the trash: the bin, its two areas, and each item.
    async fn listing(
        ctx: &Ctx<'_>,
        target: &Target,
        list: TrashList<'_>,
        body: web::Payload,
    ) -> HttpResponse {
        let store = &ctx.cloud.store;
        match list {
            TrashList::Areas => {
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
            TrashList::Items => {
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
            TrashList::Item(stored) => {
                let req = match parse_request(body).await {
                    Ok(r) => r,
                    Err(r) => return *r,
                };
                match store.trashed_by_stored(&target.owner, stored) {
                    Ok(i) => multistatus(&[Trash::trash_response(target, &i, &req)]),
                    Err(e) => store_error(&e),
                }
            }
            TrashList::Restore => {
                let r = Response::collection(format!("{}/restore/", target.base));
                multistatus(&[r])
            }
            TrashList::Nowhere => method_not_allowed(),
        }
    }

    fn trash_response(target: &Target, i: &Trashed, req: &PropRequest) -> Response {
        let mime = mime_for(i.name(), false);
        let item = Discarded::build()
            .id(i.id())
            .original(i.original())
            .name(i.name())
            .mime(&mime)
            .dir(i.dir())
            .size(i.size())
            .deleted(i.deleted())
            .stored(i.stored())
            .done();
        item.response(&target.base, req)
    }
}
