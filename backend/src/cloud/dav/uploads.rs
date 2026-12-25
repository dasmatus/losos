//! Chunked `Uploads::uploads` (`/remote.php/dav/uploads/`), the desktop client's way to send a large file.

use super::chunks::Chunks;
use super::{
    commit_upload, content_length, depth, destination, header_str, method_not_allowed, multistatus,
    options, receive, store_error, Ctx, Space, Target,
};
use crate::cloud::store::StoreError;
use crate::cloud::xml::Response;
use actix_web::{web, HttpResponse};
use losos_cloud_core::dav::{Chunks as Pieces, UploadAsk};

// ── Chunked uploads ─────────────────────────────────────────────────────────

pub struct Uploads;

impl Uploads {
    fn transfer_dir(
        ctx: &Ctx<'_>,
        target: &Target,
    ) -> Result<(std::path::PathBuf, String), Box<HttpResponse>> {
        let Some(transfer) = UploadAsk::transfer(&target.rest) else {
            return Err(Box::new(method_not_allowed()));
        };
        let dir = ctx
            .cloud
            .store
            .uploads_dir(&target.owner)
            .map_err(|e| store_error(&e))?
            .join(format!("t-{transfer}"));
        Ok((dir, transfer.to_owned()))
    }

    /// Chunk names in the order they are joined.
    pub fn chunk_order(names: &mut [String]) {
        Pieces::order(names);
    }

    pub(super) async fn uploads(
        ctx: &Ctx<'_>,
        target: &Target,
        method: &str,
        body: web::Payload,
    ) -> HttpResponse {
        if target.rest.is_empty() {
            return match method {
                "PROPFIND" => {
                    let r = Response::collection(format!("{}/", target.base));
                    multistatus(&[r])
                }
                _ => method_not_allowed(),
            };
        }
        let (dir, transfer) = match Uploads::transfer_dir(ctx, target) {
            Ok(v) => v,
            Err(r) => return *r,
        };
        match UploadAsk::of(method, &target.rest) {
            UploadAsk::Start => {
                if dir.exists() {
                    return method_not_allowed();
                }
                if let Err(e) = std::fs::create_dir_all(&dir) {
                    return store_error(&e.into());
                }
                if let Some(d) = header_str(ctx.req, "destination") {
                    let _ = std::fs::write(dir.join(".destination"), d);
                }
                HttpResponse::Created().finish()
            }
            UploadAsk::Chunk(name) => {
                if !dir.is_dir() {
                    return store_error(&StoreError::Conflict);
                }
                let expected = content_length(ctx.req);
                let (temp, _) = match receive(ctx.cloud, &target.owner, body, expected).await {
                    Ok(v) => v,
                    Err(r) => return *r,
                };
                let target = dir.join(name);
                let existed = target.exists();
                if let Err(e) = temp.persist(&target) {
                    return store_error(&e.error.into());
                }
                if existed {
                    HttpResponse::NoContent().finish()
                } else {
                    HttpResponse::Created().finish()
                }
            }
            UploadAsk::List => Uploads::listing(ctx, target, &dir, &transfer),
            UploadAsk::Finish => Uploads::finish(ctx, target, &dir).await,
            UploadAsk::Cancel => {
                let _ = std::fs::remove_dir_all(&dir);
                HttpResponse::NoContent().finish()
            }
            UploadAsk::Options => options(),
            UploadAsk::Refused => method_not_allowed(),
        }
    }

    /// PROPFIND on a transfer: the transfer and the chunks it holds so far.
    fn listing(
        ctx: &Ctx<'_>,
        target: &Target,
        dir: &std::path::Path,
        transfer: &str,
    ) -> HttpResponse {
        if !dir.is_dir() {
            return store_error(&StoreError::NotFound);
        }
        let mut chunks = Vec::new();
        if depth(ctx.req) != Some(0) {
            let mut names = Chunks::chunk_names(dir);
            Uploads::chunk_order(&mut names);
            for name in names {
                let size = std::fs::metadata(dir.join(&name)).map_or(0, |m| m.len());
                chunks.push((name, size));
            }
        }
        multistatus(&Pieces::listing(&target.base, transfer, &chunks))
    }

    /// MOVE of `.file`: the chunks joined into the file the client names.
    async fn finish(ctx: &Ctx<'_>, target: &Target, dir: &std::path::Path) -> HttpResponse {
        if !dir.is_dir() {
            return store_error(&StoreError::NotFound);
        }
        let d = match destination(ctx, Space::Files) {
            Ok(d) => d,
            Err(r) => return *r,
        };
        if d.rest.is_empty() {
            return store_error(&StoreError::Conflict);
        }
        if ctx.locked(&d.owner, &d.rest) {
            return Ctx::locked_response();
        }
        let total = header_str(ctx.req, "oc-total-length").and_then(|v| v.parse::<u64>().ok());
        let joined = match Chunks::assemble(ctx, &target.owner, dir, total).await {
            Ok(v) => v,
            Err(r) => return *r,
        };
        let r = commit_upload(ctx, &d, &d.rest, joined.0, &joined.1);
        if r.status().is_success() {
            let _ = std::fs::remove_dir_all(dir);
        }
        r
    }
}
