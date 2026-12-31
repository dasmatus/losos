//! `PUT /files/content?pack=1`: the body is a new LosOS Office document's
//! MDX, or a diagram's JSON Canvas, and `path` names its packed file
//! (`.paperx`, `.slidesx`, `.tmpltx`, `.canvasx`). The box packs it, so a new
//! document is one file from the start and its pictures go inside it. The
//! page has no xz of its own to do this.

use super::pictures::Pictures;
use super::{error, store_error};
use crate::cloud::store::StoreError;
use crate::cloud::Cloud;
use crate::office::archive::{pack_plain, Kind};
use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
use losos_office_core::package::PackageLimits;
use std::io::Read;
use std::path::Path;
use tempfile::NamedTempFile;

/// Why an upload was not packed.
#[derive(Debug)]
pub(super) enum Packing {
    /// The file's name is not a packed document's.
    BadName,
    /// Longer than a document may be.
    TooLarge,
    /// Not text.
    NotText,
    /// The packer's own words.
    Refused(String),
    /// The upload could not be read back.
    Unreadable(std::io::Error),
    /// The packer stopped.
    Stopped,
}

impl Packing {
    /// The name without its extension, and the kind, of the packed file at
    /// `path`.
    pub(super) fn named(path: &str) -> Option<(String, Kind)> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let (stem, ext) = name.rsplit_once('.')?;
        Some((stem.to_owned(), Kind::from_ext(&ext.to_ascii_lowercase())?))
    }

    /// Whether `size` bytes are more than a document of `kind` may have.
    pub(super) fn is_too_large(kind: Kind, size: u64) -> bool {
        usize::try_from(size).map_or(true, |size| size > PackageLimits::document(kind))
    }

    /// The answer to the upload.
    pub(super) fn answer(self) -> HttpResponse {
        let bad = |code, message: &str| error(StatusCode::BAD_REQUEST, code, message);
        match self {
            Self::BadName => bad("badName", "not a packed document"),
            Self::TooLarge => error(
                StatusCode::PAYLOAD_TOO_LARGE,
                "tooLarge",
                "the document is too large",
            ),
            Self::NotText => bad("badBody", "the document is not UTF-8"),
            Self::Refused(why) => bad("badBody", &why),
            Self::Unreadable(why) => store_error(&StoreError::from(why)),
            Self::Stopped => error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "packing failed",
            ),
        }
    }

    /// The document in the file at `path`, never reading more of it into
    /// memory than a document may have.
    fn document(kind: Kind, path: &Path) -> Result<String, Packing> {
        let file = std::fs::File::open(path).map_err(Self::Unreadable)?;
        let size = file.metadata().map_err(Self::Unreadable)?.len();
        if Self::is_too_large(kind, size) {
            return Err(Self::TooLarge);
        }
        let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or_default());
        file.take(size)
            .read_to_end(&mut bytes)
            .map_err(Self::Unreadable)?;
        String::from_utf8(bytes).map_err(|_| Self::NotText)
    }

    /// Pack the uploaded `temp` for the file `path` of `login`: the packed
    /// file and its SHA-1. A diagram takes its `pictures` along.
    pub(super) async fn upload(
        cloud: &Cloud,
        login: &str,
        path: &str,
        temp: NamedTempFile,
        pictures: Pictures,
    ) -> Result<(NamedTempFile, String), Box<HttpResponse>> {
        let Some((stem, kind)) = Self::named(path) else {
            return Err(Box::new(Self::BadName.answer()));
        };
        let packed = web::block(move || {
            let document = Self::document(kind, temp.path())?;
            drop(temp);
            let packed = match kind {
                Kind::Canvas => pictures.pack(&stem, &document),
                Kind::Paper | Kind::Slides | Kind::Template => {
                    pack_plain(kind, &stem, &document, &mut |_| None)
                }
            };
            packed.map_err(|why| Self::Refused(why.to_string()))
        })
        .await
        .unwrap_or(Err(Self::Stopped))
        .map_err(|why| Box::new(why.answer()))?;
        let mut out = cloud
            .store
            .temp_file(login)
            .map_err(|e| Box::new(store_error(&e)))?;
        std::io::Write::write_all(&mut out, &packed)
            .map_err(|e| Box::new(Self::Unreadable(e).answer()))?;
        Ok((out, crate::cloud::util::sha1_hex(&packed)))
    }
}

#[cfg(test)]
mod tests;
