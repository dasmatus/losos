//! The files of a knowledge base, one at a time: a note's text, a file, and
//! a picture inside a packed diagram.

use super::{inside, param, Site, Vault};
use crate::cloud::api::store_error;
use crate::cloud::dav::{serve_file, Served};
use crate::cloud::store::{join, Entry};
use crate::cloud::Cloud;
use crate::office::archive::{is_packed, unpack, unpack_full};
use actix_web::http::header;
use actix_web::{HttpRequest, HttpResponse};
use std::path::Path;

/// The files a site publishes.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Published<'site> {
    cloud: &'site Cloud,
    site: &'site Site,
    vault: &'site Vault,
}

impl Published<'_> {
    /// `note`, `file` or `picture` of `?path=`, or `None` when the site has
    /// no such file.
    pub(super) fn answer(&self, req: &HttpRequest, call: &str) -> Option<HttpResponse> {
        let rel = param(req, "path").as_deref().and_then(inside)?;
        let listed = if call == "file" {
            self.vault.files().iter().any(|file| *file.path() == rel)
        } else {
            let mut notes = self.vault.notes().iter().chain(self.vault.canvases());
            notes.any(|note| *note.path() == rel)
        };
        if !listed {
            return None;
        }
        let full = join(self.site.folder.as_deref().unwrap_or_default(), &rel);
        let store = &self.cloud.store;
        let entry = store
            .stat(&self.site.owner, &full)
            .ok()
            .filter(|entry| !entry.dir())?;
        let disk = store.disk_path(&self.site.owner, &full);
        match call {
            "picture" => Self::picture(&disk, &entry, &param(req, "name")?),
            "note" if is_packed(entry.name()) => Self::text(&disk),
            _ => {
                let mime = match call {
                    "note" => "text/markdown; charset=utf-8",
                    _ => entry.mime().as_str(),
                };
                Some(serve_file(
                    req,
                    &disk,
                    Served::default()
                        .with_name(entry.name())
                        .with_content_type(mime)
                        .with_etag(Some(entry.etag()))
                        .with_mtime(entry.mtime()),
                ))
            }
        }
    }

    /// The text of a packed diagram.
    fn text(disk: &Path) -> Option<HttpResponse> {
        let raw = match std::fs::read(disk) {
            Ok(raw) => raw,
            Err(error) => return Some(store_error(&error.into())),
        };
        let package = unpack(&raw).ok()?;
        Some(
            HttpResponse::Ok()
                .content_type("text/markdown; charset=utf-8")
                .body(package.into_document()),
        )
    }

    /// The picture `name` inside a packed diagram.
    fn picture(disk: &Path, entry: &Entry, name: &str) -> Option<HttpResponse> {
        if !is_packed(entry.name()) {
            return None;
        }
        let (mut package, manifest) = unpack_full(&std::fs::read(disk).ok()?).ok()?;
        let at = package.media().iter().position(|(own, _)| own == name)?;
        let (_, bytes) = package.media_mut().swap_remove(at);
        let mime = manifest
            .media()
            .iter()
            .find(|media| media.name() == name)?
            .mime()
            .clone();
        Some(
            HttpResponse::Ok()
                .insert_header((header::CONTENT_TYPE, mime))
                .body(bytes),
        )
    }
}
