//! The file routes of `/cloud/api/`: listing, folders, moves, the trash
//! button, favourites and the lists the app's sidebar shows.

use super::{json_body, list, locked, ok, param, path_param, store_error, Call};
use crate::cloud::store::{clean_path, StoreError};
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct PathBody {
    path: String,
}

#[derive(Deserialize)]
struct FromTo {
    from: String,
    to: String,
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize)]
struct Paths {
    paths: Vec<String>,
}

#[derive(Deserialize)]
struct Favorite {
    path: String,
    favorite: bool,
}

impl Call<'_> {
    /// `files/…`, but the content and its versions.
    pub(super) async fn files(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            req, cloud, login, ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("GET", ["files"]) => {
                let path = match path_param(req) {
                    Ok(p) => p,
                    Err(r) => return Ok(*r),
                };
                let folder = match store.stat(login, &path) {
                    Ok(f) => f,
                    Err(e) => return Ok(store_error(&e)),
                };
                if !folder.dir {
                    return Ok(ok(json!({ "folder": folder, "entries": [] })));
                }
                match store.list(login, &path) {
                    Ok(entries) => ok(json!({ "folder": folder, "entries": entries })),
                    Err(e) => store_error(&e),
                }
            }
            ("GET", ["files", "by-id", id]) => match id.parse::<i64>() {
                Ok(id) => match store.by_id(login, id) {
                    Ok(e) => ok(e),
                    Err(e) => store_error(&e),
                },
                Err(_) => store_error(&StoreError::NotFound),
            },
            ("POST", ["files", "folder"]) => {
                let b: PathBody = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                match clean_path(&b.path).and_then(|p| store.mkdir(login, &p)) {
                    Ok(e) => ok(e),
                    Err(e) => store_error(&e),
                }
            }
            ("POST", ["files", op @ ("move" | "copy")]) => {
                let b: FromTo = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                let (Ok(from), Ok(to)) = (clean_path(&b.from), clean_path(&b.to)) else {
                    return Ok(store_error(&StoreError::BadName));
                };
                let touched: &[&str] = if *op == "move" { &[&from, &to] } else { &[&to] };
                if let Some(r) = locked(cloud, login, touched) {
                    return Ok(r);
                }
                let r = if *op == "move" {
                    store.rename(login, &from, &to, b.overwrite)
                } else {
                    store.copy(login, &from, &to, b.overwrite)
                };
                match r {
                    Ok(w) => ok(w.entry),
                    Err(e) => store_error(&e),
                }
            }
            _ => return self.file_lists(segs, body).await,
        })
    }

    /// Deleting, favourites and the lists the sidebar shows.
    pub(super) async fn file_lists(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let Call {
            req, cloud, login, ..
        } = *self;
        let store = &cloud.store;
        Ok(match (self.method, segs) {
            ("POST", ["files", "delete"]) => {
                let b: Paths = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                let cleaned: Vec<String> =
                    b.paths.iter().filter_map(|p| clean_path(p).ok()).collect();
                let refs: Vec<&str> = cleaned.iter().map(String::as_str).collect();
                if let Some(r) = locked(cloud, login, &refs) {
                    return Ok(r);
                }
                let mut trashed: Vec<crate::cloud::store::Trashed> = Vec::new();
                for p in &b.paths {
                    let p = match clean_path(p) {
                        Ok(p) => p,
                        Err(e) => return Ok(store_error(&e)),
                    };
                    // A folder and something inside it, both ticked: the folder
                    // took the file along, so the file is done, not missing.
                    if trashed
                        .iter()
                        .any(|t| crate::cloud::store::is_within(&p, &t.original))
                    {
                        continue;
                    }
                    match store.delete(login, &p, None) {
                        Ok(t) => trashed.push(t),
                        Err(e) => return Ok(store_error(&e)),
                    }
                }
                ok(json!({ "trashed": trashed }))
            }
            ("POST", ["files", "favorite"]) => {
                let b: Favorite = match json_body(body).await {
                    Ok(b) => b,
                    Err(r) => return Ok(*r),
                };
                match clean_path(&b.path).and_then(|p| store.set_favorite(login, &p, b.favorite)) {
                    Ok(e) => ok(e),
                    Err(e) => store_error(&e),
                }
            }
            ("GET", ["files", "recent"]) => list(store.recent(login, 100)),
            ("GET", ["files", "favorites"]) => list(store.favorites(login)),
            ("GET", ["files", "search"]) => {
                let q = param(req, "q").unwrap_or_default();
                if q.trim().is_empty() {
                    return Ok(ok(json!({ "entries": [] })));
                }
                let limit = param(req, "limit")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(200)
                    .clamp(1, 200);
                list(store.search(login, q.trim(), limit))
            }
            ("GET", ["files", "media"]) => {
                let kinds: &[&str] = match param(req, "kind").as_deref() {
                    Some("video") => &["video/"],
                    Some("audio") => &["audio/"],
                    Some("image") => &["image/"],
                    _ => &["image/", "video/"],
                };
                let limit = param(req, "limit")
                    .and_then(|l| l.parse().ok())
                    .unwrap_or(500usize)
                    .min(5000);
                list(store.by_mime_prefix(login, kinds, limit))
            }
            _ => return Err(body),
        })
    }
}
