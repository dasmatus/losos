//! `PUT /files/content?pack=1`: the body is a new LosOS Office document's
//! MDX and `path` names its packed file (`.paperx`, `.slidesx`, `.tmpltx`).
//! The box packs it, so a new document is one file from the start and its
//! pictures go inside it. The page has no xz of its own to do this.

use super::{error, store_error};
use crate::cloud::store::StoreError;
use crate::cloud::Cloud;
use crate::office::archive::{pack_plain, Kind, MAX_DOCUMENT};
use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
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
    /// Whether `size` bytes are more than a document may have.
    pub(super) fn is_too_large(size: u64) -> bool {
        usize::try_from(size).map_or(true, |size| size > MAX_DOCUMENT)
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
    fn document(path: &Path) -> Result<String, Packing> {
        let file = std::fs::File::open(path).map_err(Self::Unreadable)?;
        let size = file.metadata().map_err(Self::Unreadable)?.len();
        if Self::is_too_large(size) {
            return Err(Self::TooLarge);
        }
        let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or_default());
        file.take(size)
            .read_to_end(&mut bytes)
            .map_err(Self::Unreadable)?;
        String::from_utf8(bytes).map_err(|_| Self::NotText)
    }

    /// Pack the uploaded `temp` for the file `path` of `login`: the packed
    /// file and its SHA-1.
    pub(super) async fn upload(
        cloud: &Cloud,
        login: &str,
        path: &str,
        temp: NamedTempFile,
    ) -> Result<(NamedTempFile, String), Box<HttpResponse>> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let named = name
            .rsplit_once('.')
            .and_then(|(stem, ext)| Some((stem.to_owned(), Kind::from_ext(ext)?)));
        let Some((stem, kind)) = named else {
            return Err(Box::new(Self::BadName.answer()));
        };
        let packed = web::block(move || {
            let document = Self::document(temp.path())?;
            drop(temp);
            pack_plain(kind, &stem, &document, &mut |_| None)
                .map_err(|why| Self::Refused(why.to_string()))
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
mod tests {
    use super::*;

    #[test]
    fn a_huge_upload_is_refused_before_it_is_read() {
        let temp = NamedTempFile::new().unwrap();
        // A sparse terabyte: reading it whole would take that much memory.
        temp.as_file().set_len(1 << 40).unwrap();
        let refused = Packing::document(temp.path()).unwrap_err();
        assert!(matches!(refused, Packing::TooLarge), "{refused:?}");
        assert_eq!(refused.answer().status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[test]
    fn a_document_that_fits_is_read_whole() {
        let temp = NamedTempFile::new().unwrap();
        std::fs::write(temp.path(), "# Káva\n").unwrap();
        assert_eq!(Packing::document(temp.path()).unwrap(), "# Káva\n");
        std::fs::write(temp.path(), [0xff, 0xfe]).unwrap();
        let refused = Packing::document(temp.path()).unwrap_err();
        assert!(matches!(refused, Packing::NotText), "{refused:?}");
    }
}
