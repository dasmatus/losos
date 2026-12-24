//! A file's content up and down, and its earlier versions.

use super::packing::Packing;
use super::{json_body, locked, ok, param, path_param, store_error, Call};
use crate::cloud::dav::{receive, serve_file, Served};
use crate::cloud::store::{Commit, StoreError};
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct VersionRef {
    id: i64,
    mtime: i64,
}

impl Call<'_> {
    /// `files/content` and `files/versions…`.
    pub(super) async fn content(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            req, cloud, login, ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("PUT", ["files", "content"]) => {
                let path = match path_param(req) {
                    Ok(p) => p,
                    Err(r) => return Ok(*r),
                };
                match store.stat(login, crate::cloud::store::parent_of(&path).unwrap_or("")) {
                    Ok(p) if p.dir => {}
                    _ => return Ok(store_error(&StoreError::Conflict)),
                }
                if let Some(r) = locked(cloud, login, &[&path]) {
                    return Ok(r);
                }
                let expected = req
                    .headers()
                    .get("content-length")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse().ok());
                let pack = param(req, "pack").is_some();
                if pack && expected.is_some_and(Packing::is_too_large) {
                    return Ok(Packing::TooLarge.answer());
                }
                let (temp, sha) = match receive(cloud, login, body, expected).await {
                    Ok(v) => v,
                    Err(r) => return Ok(*r),
                };
                let (temp, sha) = if pack {
                    match Packing::upload(cloud, login, &path, temp).await {
                        Ok(v) => v,
                        Err(r) => return Ok(*r),
                    }
                } else {
                    (temp, sha)
                };
                let mtime = param(req, "mtime").and_then(|m| m.parse::<i64>().ok());
                let if_match = param(req, "ifMatch");
                let none = param(req, "ifNew").is_some();
                match store.commit_file(
                    login,
                    &path,
                    temp,
                    Commit {
                        mtime,
                        if_match: if_match.as_deref(),
                        if_none_match_any: none,
                        checksum: Some(format!("SHA1:{sha}").as_str()),
                    },
                ) {
                    Ok(w) => {
                        cloud.changed(login, &w.entry);
                        ok(w.entry)
                    }
                    Err(e) => store_error(&e),
                }
            }
            ("GET" | "HEAD", ["files", "content"]) => {
                let path = match path_param(req) {
                    Ok(p) => p,
                    Err(r) => return Ok(*r),
                };
                let e = match store.stat(login, &path) {
                    Ok(e) if !e.dir => e,
                    Ok(_) => return Ok(store_error(&StoreError::Conflict)),
                    Err(e) => return Ok(store_error(&e)),
                };
                serve_file(
                    req,
                    &store.disk_path(login, &path),
                    Served {
                        name: &e.name,
                        content_type: &e.mime,
                        etag: Some(&e.etag),
                        mtime: e.mtime,
                        file_id: Some(store.oc_id(e.id)),
                        download: param(req, "download").is_some(),
                    },
                )
            }
            _ => return self.versions(segs, body).await,
        })
    }

    /// A file's earlier versions: listed, read and restored.
    pub(super) async fn versions(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            req, cloud, login, ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("GET", ["files", "versions"]) => {
                let path = match path_param(req) {
                    Ok(p) => p,
                    Err(r) => return Ok(*r),
                };
                match store.versions(login, &path) {
                    Ok(v) => ok(json!({ "versions": v })),
                    Err(e) => store_error(&e),
                }
            }
            ("GET", ["files", "versions", id, mtime]) => {
                let (Ok(id), Ok(mtime)) = (id.parse::<i64>(), mtime.parse::<i64>()) else {
                    return Ok(store_error(&StoreError::NotFound));
                };
                let e = match store.by_id(login, id) {
                    Ok(e) => e,
                    Err(e) => return Ok(store_error(&e)),
                };
                match store.version_path(login, id, mtime) {
                    Ok(p) => serve_file(
                        req,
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
            ("POST", ["files", "versions", "restore"]) => {
                let b: VersionRef = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                if let Ok(e) = store.by_id(login, b.id) {
                    if let Some(r) = locked(cloud, login, &[&e.path]) {
                        return Ok(r);
                    }
                }
                match store.restore_version(login, b.id, b.mtime) {
                    Ok(e) => {
                        cloud.changed(login, &e);
                        ok(e)
                    }
                    Err(e) => store_error(&e),
                }
            }
            _ => return Err(body),
        })
    }
}
