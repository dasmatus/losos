//! `WebDAV`'s view of a file's earlier versions, as the desktop client asks.

use super::{
    depth, method_not_allowed, multistatus, options, parse_request, serve_file, store_error, Ctx,
    Served, Target,
};
use crate::cloud::store::StoreError;
use crate::cloud::util::encode_path;
use crate::cloud::xml::Response;
use actix_web::{web, HttpResponse};
use losos_cloud_core::dav::{Earlier, VersionAsk};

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
        match VersionAsk::of(method, &target.rest) {
            VersionAsk::List(id) => {
                let req = match parse_request(body).await {
                    Ok(r) => r,
                    Err(r) => return *r,
                };
                let Some(id) = id else {
                    return store_error(&StoreError::NotFound);
                };
                if let Err(e) = store.by_id(&target.owner, id) {
                    return store_error(&e);
                }
                let list = store.versions_of(&target.owner, id);
                let r = Response::collection(format!("{}/versions/{id}/", target.base));
                let mut out = vec![r];
                if depth(ctx.req) != Some(0) {
                    out.extend(list.iter().map(|v| {
                        let version = Earlier {
                            file: id,
                            mtime: v.mtime,
                            size: v.size,
                        };
                        version.response(&target.base, &req)
                    }));
                }
                multistatus(&out)
            }
            VersionAsk::Download(version) => {
                let Some((id, mtime)) = version else {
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
            VersionAsk::Restore(version) => {
                let Some((id, mtime)) = version else {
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
            VersionAsk::Folder => {
                let r =
                    Response::collection(format!("{}/{}", target.base, encode_path(&target.rest)));
                multistatus(&[r])
            }
            VersionAsk::Options => options(),
            VersionAsk::Refused => method_not_allowed(),
        }
    }
}
