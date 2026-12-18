//! Chunked `Uploads::uploads` (`/remote.php/dav/uploads/`), the desktop client's way to send a large file.

use super::chunks::Chunks;
use super::{
    commit_upload, content_length, depth, destination, header_str, method_not_allowed, multistatus,
    options, receive, store_error, Ctx, Space, Target,
};
use crate::cloud::store::StoreError;
use crate::cloud::util::encode_path;
use crate::cloud::xml::{Name, Response, DAV};
use actix_web::{web, HttpResponse};

// ── Chunked uploads ─────────────────────────────────────────────────────────

pub struct Uploads;

impl Uploads {
    fn transfer_dir(
        ctx: &Ctx<'_>,
        target: &Target,
    ) -> Result<(std::path::PathBuf, String), Box<HttpResponse>> {
        let transfer = target.rest.split('/').next().unwrap_or_default().to_owned();
        if transfer.is_empty() {
            return Err(Box::new(method_not_allowed()));
        }
        let dir = ctx
            .cloud
            .store
            .uploads_dir(&target.owner)
            .map_err(|e| store_error(&e))?
            .join(format!("t-{transfer}"));
        Ok((dir, transfer))
    }

    /// Chunk names in the order they are joined: by number where they are
    /// numbers (`1`…`10000`, or Nextcloud's older zero-padded offsets), else by
    /// name.
    pub fn chunk_order(names: &mut [String]) {
        names.sort_by(|a, b| {
            let key = |s: &str| {
                s.split('-')
                    .next()
                    .and_then(|n| n.parse::<u64>().ok())
                    .unwrap_or(u64::MAX)
            };
            key(a).cmp(&key(b)).then_with(|| a.cmp(b))
        });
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
        let chunk = target.rest.split_once('/').map(|(_, c)| c.to_owned());
        match (method, chunk.as_deref()) {
            ("MKCOL", None) => {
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
            ("PUT", Some(name)) if !name.contains('/') && !name.starts_with('.') => {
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
            ("PROPFIND", None) => Uploads::listing(ctx, target, &dir, &transfer),
            ("MOVE", Some(".file")) => Uploads::finish(ctx, target, &dir).await,
            ("DELETE", None) => {
                let _ = std::fs::remove_dir_all(&dir);
                HttpResponse::NoContent().finish()
            }
            ("OPTIONS", _) => options(),
            _ => method_not_allowed(),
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
        let mut out = Vec::new();
        let r = Response::collection(format!("{}/{}/", target.base, encode_path(transfer)));
        out.push(r);
        if depth(ctx.req) != Some(0) {
            let mut names = Chunks::chunk_names(dir);
            Uploads::chunk_order(&mut names);
            for n in names {
                let size = std::fs::metadata(dir.join(&n)).map_or(0, |m| m.len());
                let mut r = Response::new(format!(
                    "{}/{}/{}",
                    target.base,
                    encode_path(transfer),
                    encode_path(&n)
                ));
                r.found
                    .push((Name::new(DAV, "resourcetype"), String::new()));
                r.found
                    .push((Name::new(DAV, "getcontentlength"), size.to_string()));
                out.push(r);
            }
        }
        multistatus(&out)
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
