//! The members a packed document may have, by name.

use super::{ArchiveError, Kind, PackageLimits};
use crate::file_name::FileName;
use alloc::borrow::Cow;
use alloc::format;
use alloc::string::{String, ToString};

/// One member of a packed document, ready to be written.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Member<'package> {
    name: String,
    data: Cow<'package, [u8]>,
}

/// The names of a packed document's members and the checks on them.
pub struct MemberName;

impl MemberName {
    pub(super) const fn mimetype() -> &'static str {
        "mimetype"
    }

    pub(super) const fn manifest() -> &'static str {
        "manifest.json"
    }

    /// The member a document of `kind` is in.
    #[must_use]
    pub const fn document(kind: Kind) -> &'static str {
        match kind {
            Kind::Canvas => "document.canvas",
            Kind::Paper | Kind::Slides | Kind::Template => "document.mdx",
        }
    }

    /// The document member a package of `kind` may not have.
    pub(super) const fn other_document(kind: Kind) -> &'static str {
        match kind {
            Kind::Canvas => Self::document(Kind::Paper),
            Kind::Paper | Kind::Slides | Kind::Template => Self::document(Kind::Canvas),
        }
    }

    /// Where the pictures are; a canvas names them with it.
    #[must_use]
    pub const fn media_prefix() -> &'static str {
        "media/"
    }

    /// The member that holds the picture `name`.
    pub(crate) fn media(name: &str) -> String {
        format!("{}{name}", Self::media_prefix())
    }

    /// Strips a single leading `./`, then refuses absolute paths, any `..`
    /// component, backslashes and NUL.
    pub(super) fn safe(raw: &str) -> Result<String, ArchiveError> {
        let name = raw.strip_prefix("./").unwrap_or(raw);
        if name.contains('\0') {
            return Err(ArchiveError::Unsafe(format!(
                "archive member {name:?} contains NUL"
            )));
        }
        if name.contains('\\') {
            return Err(ArchiveError::Unsafe(format!(
                "archive member {name:?} contains a backslash"
            )));
        }
        if name.starts_with('/') || name.split('/').any(|part| part == "..") {
            return Err(ArchiveError::Unsafe(format!(
                "unsafe archive member {name:?}"
            )));
        }
        Ok(name.to_string())
    }

    /// Whether `name` is a safe single picture name inside `media/`: one plain
    /// component, no `/`, no `..`, and a valid file name.
    #[must_use]
    pub fn valid_media(name: &str) -> bool {
        !name.is_empty() && !name.contains('/') && FileName::valid(name)
    }

    /// Per-member size cap for an allowlisted member; `None` if not allowlisted.
    pub(super) fn cap(name: &str) -> Option<u64> {
        if name == Self::mimetype() {
            Some(PackageLimits::mimetype())
        } else if name == Self::manifest() {
            Some(PackageLimits::manifest())
        } else if let Some(kind) = [Kind::Paper, Kind::Canvas]
            .into_iter()
            .find(|kind| name == Self::document(*kind))
        {
            Some(PackageLimits::document(kind) as u64)
        } else {
            name.strip_prefix(Self::media_prefix())
                .filter(|media| Self::valid_media(media))
                .map(|_| PackageLimits::media())
        }
    }
}
