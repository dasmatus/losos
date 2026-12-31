//! Notes: a folder of Markdown files read as a vault, the way Obsidian
//! reads one, so a vault synced to the same folder opens in either.
//!
//! The box lists a vault ([`vault`]): every note with what [`scan`] read
//! from it, and every other file a note may embed. The web app resolves the
//! links, draws the graph and renders the notes; their text comes from the
//! files API like any other file's, and is edited together through
//! [`crate::cloud::collab`]. A folder can also be published as a knowledge
//! base ([`kb`]), a site of its notes others can read.
//!
//! Folders and files whose name starts with a dot (`.obsidian`, `.trash`)
//! are not part of the vault, as in Obsidian.

mod found;
pub mod kb;
pub mod scan;

use crate::cloud::api::{error, store_error};
use crate::cloud::auth::Who;
use crate::cloud::store::{clean_path, Entry, StoreError};
use crate::cloud::util::decode_path;
use crate::cloud::Cloud;
use crate::office::archive::{is_packed, Plain};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
pub use found::Found;
use losos_cloud_core::notes::NoteKind;
pub use losos_cloud_core::notes::{Attachment, Hit, Note, Vault};
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Notes read once per version: file id to its `ETag` and what was read.
#[derive(Default)]
pub struct Cache {
    read: Mutex<HashMap<i64, (String, Arc<scan::Scanned>)>>,
}

impl Cache {
    fn scanned(&self, cloud: &Cloud, kind: NoteKind, e: &Entry) -> Arc<scan::Scanned> {
        if let Some((etag, s)) = self
            .read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&e.id())
        {
            if *etag == *e.etag() {
                return s.clone();
            }
        }
        let path = cloud.store.disk_path(e.owner(), e.path());
        // A packed diagram's size is mostly its pictures': its text counts.
        let read = is_packed(e.name()) || NoteKind::is_read(e.size());
        let s = Arc::new(
            read.then(|| Plain::file(&path, NoteKind::longest() + 1))
                .flatten()
                .filter(|text| NoteKind::is_read(text.len() as u64))
                .map(|text| kind.scan(&String::from_utf8_lossy(&text), decode_path))
                .unwrap_or_default(),
        );
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        // A bound on what is kept: a box with many vaults reads again.
        if read.len() > 20_000 {
            read.clear();
        }
        read.insert(e.id(), (e.etag().clone(), s.clone()));
        s
    }
}

/// The vault at `root` in `owner`'s files.
pub(crate) fn vault(
    cloud: &Cloud,
    cache: &Cache,
    owner: &str,
    root: &str,
) -> Result<Vault, StoreError> {
    let folder = cloud.store.stat(owner, root)?;
    if !folder.dir() {
        return Err(StoreError::Conflict);
    }
    let mut found = Vault::at(root, folder.name(), folder.id());
    for e in cloud.store.walk(owner, root)? {
        let Some(path) = found.relative(e.path()) else {
            continue;
        };
        if e.dir() {
            found.folders_mut().push(path);
        } else if let Some(kind) = NoteKind::of(e.name()) {
            let scanned = cache.scanned(cloud, kind, &e);
            found.add(
                kind,
                Note::build()
                    .id(e.id())
                    .path(path)
                    .size(e.size())
                    .mtime(e.mtime())
                    .etag(e.etag().clone())
                    .scanned(scanned)
                    .done(),
            );
        } else {
            found.files_mut().push(
                Attachment::build()
                    .id(e.id())
                    .path(path)
                    .mime(e.mime().clone())
                    .size(e.size())
                    .done(),
            );
        }
    }
    Ok(found)
}

fn param(req: &HttpRequest, name: &str) -> Option<String> {
    url::form_urlencoded::parse(req.query_string().as_bytes())
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.into_owned())
}

/// The vault's folder from `?path=`, cleaned.
fn root_param(req: &HttpRequest) -> Result<String, Box<HttpResponse>> {
    clean_path(&param(req, "path").unwrap_or_default()).map_err(|e| Box::new(store_error(&e)))
}

/// Calls under `/cloud/api/notes/`.
pub fn api(
    req: &HttpRequest,
    cloud: &Cloud,
    who: &Who,
    segs: &[&str],
    _body: web::Payload,
) -> HttpResponse {
    let login = who.login().as_str();
    let cache = &cloud.notes;
    match (req.method().as_str(), segs) {
        ("GET", ["vault"]) => {
            let root = match root_param(req) {
                Ok(r) => r,
                Err(r) => return *r,
            };
            match vault(cloud, cache, login, &root) {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => store_error(&e),
            }
        }
        ("GET", ["search"]) => {
            let root = match root_param(req) {
                Ok(r) => r,
                Err(r) => return *r,
            };
            let q = param(req, "q").unwrap_or_default();
            match vault(cloud, cache, login, &root) {
                Ok(v) => {
                    HttpResponse::Ok().json(json!({ "hits": Found::search(cloud, &v, login, &q) }))
                }
                Err(e) => store_error(&e),
            }
        }
        // Which vault a note or folder belongs to, for a note opened from
        // the file list.
        ("GET", ["root"]) => {
            let path = match root_param(req) {
                Ok(r) => r,
                Err(r) => return *r,
            };
            HttpResponse::Ok().json(json!({ "root": vault_root(cloud, login, &path) }))
        }
        _ => error(StatusCode::NOT_FOUND, "notFound", "no such call"),
    }
}

/// A path a client named inside a vault, cleaned, or None when it is the
/// vault itself, climbs out or is hidden.
pub(crate) fn inside(rel: &str) -> Option<String> {
    let p = clean_path(rel).ok()?;
    (!p.is_empty() && !Vault::hides(&p)).then_some(p)
}

/// The vault a note or folder belongs to: the nearest folder at or above
/// it holding `.obsidian`, as Obsidian finds its vault, or None.
pub fn vault_root(cloud: &Cloud, owner: &str, path: &str) -> Option<String> {
    let mut at = match cloud.store.stat(owner, path) {
        Ok(e) if e.dir() => Some(path.to_owned()),
        Ok(_) => crate::cloud::store::parent_of(path).map(str::to_owned),
        Err(_) => None,
    };
    while let Some(dir) = at {
        let marker = crate::cloud::store::join(&dir, ".obsidian");
        if cloud.store.stat(owner, &marker).is_ok_and(|e| e.dir()) {
            return Some(dir);
        }
        at = crate::cloud::store::parent_of(&dir).map(str::to_owned);
    }
    None
}

#[cfg(test)]
mod tests;
