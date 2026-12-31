//! The packed LosOS documents: `.paperx`, `.slidesx`, `.tmpltx` and `.canvasx`.
//!
//! A packed file is a single tar.xz (xz-compressed tar, produced with the
//! external `xz` binary like `.sheets`; see [`crate::sheets::archive`]) holding
//! everything in one file. Members are regular files only, in this order, mode
//! 0600, mtime 0, uid/gid 0:
//!
//! 1. `mimetype`: ASCII, no newline, one of `application/vnd.losos.paper+tar+xz`,
//!    `application/vnd.losos.slides+tar+xz`, `application/vnd.losos.tmplt+tar+xz`,
//!    `application/vnd.losos.canvas+tar+xz` (see [`Kind::mimetype`]).
//! 2. `manifest.json`: `{"format":"losos-office","version":1,"kind":"paper"|
//!    "slides"|"tmplt"|"canvas","name":"<document name without extension>","media":
//!    [{"name":"image1.png","mime":"image/png","size":123}]}`; unknown fields
//!    are ignored for forward compatibility (see [`Manifest`]).
//! 3. `document.mdx`: the UTF-8 MDX, exactly the bytes a plain `.paper`,
//!    `.slides` or `.tmplt` holds. In a `.canvasx`, `document.canvas`: the JSON
//!    Canvas a plain `.canvas` holds, its pictures named `media/<name>`.
//! 4. `media/<name>` for each picture, sorted by name; `<name>` is one safe
//!    file name component (see [`losos_office_core::file_name::FileName::valid`]). A
//!    picture's MIME type in the manifest comes from its extension (png, jpg,
//!    jpeg, gif, webp, svg, bmp, avif, otherwise `application/octet-stream`).
//!
//! Unpacking is safe against hostile archives and refuses, never silently
//! skipping: absolute paths, any `..` component, backslashes, NUL, a member
//! outside the allowlist above, anything but a regular file, an entry over
//! its cap, a duplicate member, a short read, a `mimetype` that does not
//! match `manifest.kind`, `format`/`version` mismatch, a media set that does
//! not match the manifest, a document that is not UTF-8, and expansion past the caps below.
//! The rules are `losos_office_core::package`; the tar and the xz are here.
//! `pack` validates the same rules on its input, so it can never write a file
//! `unpack` would refuse. A single leading `./` on a member name is stripped
//! first, as tar writers add it.

mod plain;

pub use plain::Plain;

use losos_office_core::package::{MemberName, PackageLimits, Unpacked};
use std::io::{Cursor, Read};

pub use losos_office_core::package::{ArchiveError, Kind, Manifest, MediaEntry, Package};

/// A packed file is at most 64 MiB compressed input.
pub const MAX_PACKED: usize = PackageLimits::packed();
/// Each picture under `media/`, in bytes.
pub const MAX_MEDIA: u64 = PackageLimits::media();

/// Whether `name` is a packed LosOS Office file, by extension.
#[must_use]
pub fn is_packed(name: &str) -> bool {
    crate::office::extension(name).is_some_and(|ext| Kind::from_ext(&ext).is_some())
}

/// Whether `name` is a safe single picture name inside `media/`.
pub(crate) fn valid_media_name(name: &str) -> bool {
    MemberName::valid_media(name)
}

/// The tar inside a packed document.
struct Tar;

impl Tar {
    /// Same style as `sheets::archive::tar_member`: regular file, mode 0600,
    /// mtime 0, uid/gid 0.
    fn append(
        builder: &mut tar::Builder<Vec<u8>>,
        name: &str,
        data: &[u8],
    ) -> Result<(), ArchiveError> {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o600);
        header.set_mtime(0);
        header.set_uid(0);
        header.set_gid(0);
        header.set_cksum();
        builder
            .append_data(&mut header, name, data)
            .map_err(|error| Self::failed(&error))
    }

    /// Every member of the tar, each checked by name, type and size.
    fn members(tar_bytes: Vec<u8>) -> Result<Unpacked, ArchiveError> {
        let mut unpacked = Unpacked::default();
        let mut archive = tar::Archive::new(Cursor::new(tar_bytes));
        for entry in archive.entries().map_err(|error| Self::failed(&error))? {
            let mut entry = entry.map_err(|error| Self::failed(&error))?;
            let size = entry.size();
            let regular = entry.header().entry_type().is_file();
            let name = unpacked.admit(entry.path_bytes().as_ref(), regular, size)?;
            let mut data = Vec::new();
            entry
                .read_to_end(&mut data)
                .map_err(|error| Self::failed(&error))?;
            unpacked.keep(name, size, data)?;
        }
        Ok(unpacked)
    }

    fn failed(error: &std::io::Error) -> ArchiveError {
        ArchiveError::Tar(error.to_string())
    }
}

/// Packs a document into tar.xz bytes, validating every rule `unpack` checks.
pub(crate) fn pack(package: &Package) -> Result<Vec<u8>, ArchiveError> {
    let mut builder = tar::Builder::new(Vec::new());
    for member in package.members()? {
        Tar::append(&mut builder, member.name(), member.data())?;
    }
    let tar = builder.into_inner().map_err(|error| Tar::failed(&error))?;
    crate::sheets::archive::Xz::xz_compress(&tar, PackageLimits::extract(), MAX_PACKED as u64)
        .map_err(ArchiveError::Xz)
}

/// Unpacks a packed document, applying every safety rule; nothing is skipped
/// silently and nothing is written to disk.
/// # Errors
/// When the work it names fails; the error says why.
pub fn unpack(bytes: &[u8]) -> Result<Package, ArchiveError> {
    unpack_full(bytes).map(|(package, _)| package)
}

/// Like [`unpack`], but also returns the parsed `manifest.json`, including
/// each picture's `mime`.
pub(crate) fn unpack_full(bytes: &[u8]) -> Result<(Package, Manifest), ArchiveError> {
    if bytes.len() > MAX_PACKED {
        return Err(ArchiveError::TooLarge);
    }
    let tar_bytes =
        crate::sheets::archive::Xz::xz_decompress_bytes(bytes, PackageLimits::extract())
            .map_err(ArchiveError::Xz)?;
    Tar::members(tar_bytes)?.document()
}

/// Unpacks `bytes`, swaps the document, re-packs; kind, name and media are
/// kept.
pub(crate) fn replace_document(bytes: &[u8], document: &str) -> Result<Vec<u8>, ArchiveError> {
    let mut package = unpack(bytes)?;
    package.set_document(document.to_string());
    pack(&package)
}

/// Packs a plain document into a packed
/// sibling (`.paperx`, `.canvasx` …), with every picture `read_picture` gives
/// for its `src="..."` values; see [`Package::from_plain`].
/// # Errors
/// When the work it names fails; the error says why.
pub fn pack_plain(
    kind: Kind,
    name: &str,
    document: &str,
    read_picture: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Vec<u8>, ArchiveError> {
    pack(&Package::from_plain(kind, name, document, read_picture))
}

#[cfg(test)]
mod tests;
