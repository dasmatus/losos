//! The packed LosOS documents: `.paperx`, `.slidesx`, `.tmpltx` and `.canvasx`.
//!
//! The rules of what a package holds. Packing refuses whatever unpacking
//! would, so no package is written that cannot be read back. The tar and xz
//! around the members are the caller's.

mod error;
mod kind;
mod limits;
mod manifest;
mod member;
mod unpacked;

pub use error::ArchiveError;
pub use kind::Kind;
pub use limits::PackageLimits;
pub use manifest::{Manifest, MediaEntry};
pub use member::{Member, MemberName};
pub use unpacked::Unpacked;

use crate::file_name::FileName;
use crate::picture::PictureType;
use crate::sources::{CanvasPictures, PictureSources};
use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A packed document in memory: kind, name (no extension), UTF-8 text and
/// `(name, bytes)` pictures, sorted by name in [`Package::members`].
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(name, document, media),
    copy(kind),
    set(document),
    edit(media),
    take(document),
    build
)]
pub struct Package {
    kind: Kind,
    name: String,
    document: String,
    media: Vec<(String, Vec<u8>)>,
}

impl Package {
    /// A plain document with its pictures, each read through `read_picture`
    /// and named by its last path component, numbered when two share one. A
    /// picture that is absent, badly named or over a cap is skipped and the
    /// document names it as before.
    pub fn from_plain(
        kind: Kind,
        name: &str,
        document: &str,
        read_picture: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Package {
        let mut media: Vec<(String, Vec<u8>)> = Vec::new();
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut rewrites = BTreeMap::new();
        let sources = match kind {
            Kind::Canvas => CanvasPictures::collect(document),
            Kind::Paper | Kind::Slides | Kind::Template => PictureSources::collect(document),
        };
        let mut gathered = 0;
        for source in sources {
            if media.len() >= PackageLimits::media_entries() {
                break;
            }
            let Some(data) = read_picture(&source) else {
                continue;
            };
            let size = data.len() as u64;
            if size > PackageLimits::media() || gathered + size > PackageLimits::gathered() {
                continue;
            }
            let last = source.rsplit('/').next().unwrap_or(&source);
            if !MemberName::valid_media(last) {
                continue;
            }
            let archive_name = PictureSources::unique_name(last, &used);
            used.insert(archive_name.clone());
            gathered += size;
            media.push((archive_name.clone(), data));
            rewrites.insert(source.clone(), archive_name);
        }
        Package {
            kind,
            name: name.to_string(),
            document: match kind {
                Kind::Canvas => CanvasPictures::rewrite(document, &rewrites),
                Kind::Paper | Kind::Slides | Kind::Template => {
                    PictureSources::rewrite(document, &rewrites)
                }
            },
            media,
        }
    }

    /// The members to write, in order: `mimetype`, `manifest.json`,
    /// the document, then `media/<name>` sorted by name.
    /// # Errors
    /// When unpacking would refuse the package.
    pub fn members(&self) -> Result<Vec<Member<'_>>, ArchiveError> {
        self.check()?;
        let mut media: Vec<&(String, Vec<u8>)> = self.media.iter().collect();
        media.sort_by(|left, right| left.0.cmp(&right.0));
        for pair in media.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(ArchiveError::Unexpected(format!(
                    "duplicate media name {:?}",
                    pair[0].0
                )));
            }
        }
        let manifest = serde_json::to_vec(&self.manifest(&media))
            .map_err(|error| ArchiveError::BadManifest(error.to_string()))?;
        let mut members = Vec::with_capacity(media.len() + 3);
        members.push(Member::new(
            MemberName::mimetype().to_string(),
            Cow::Borrowed(self.kind.mimetype().as_bytes()),
        ));
        members.push(Member::new(
            MemberName::manifest().to_string(),
            Cow::Owned(manifest),
        ));
        members.push(Member::new(
            MemberName::document(self.kind).to_string(),
            Cow::Borrowed(self.document.as_bytes()),
        ));
        members.extend(media.into_iter().map(|(name, data)| {
            Member::new(MemberName::media(name), Cow::Borrowed(data.as_slice()))
        }));
        Ok(members)
    }

    fn check(&self) -> Result<(), ArchiveError> {
        if !FileName::valid(&self.name) {
            return Err(ArchiveError::Unsafe(format!(
                "invalid document name {:?}",
                self.name
            )));
        }
        if self.document.len() > PackageLimits::document(self.kind) {
            return Err(ArchiveError::TooLarge);
        }
        if self.media.len() > PackageLimits::media_entries() {
            return Err(ArchiveError::TooManyEntries);
        }
        for (name, data) in &self.media {
            if !MemberName::valid_media(name) {
                return Err(ArchiveError::Unsafe(format!("invalid media name {name:?}")));
            }
            if data.len() as u64 > PackageLimits::media() {
                return Err(ArchiveError::TooLarge);
            }
        }
        Ok(())
    }

    fn manifest(&self, media: &[&(String, Vec<u8>)]) -> Manifest {
        Manifest::build()
            .format(Manifest::expected_format().to_string())
            .version(Manifest::expected_version())
            .kind(self.kind)
            .name(self.name.clone())
            .media(
                media
                    .iter()
                    .map(|(name, data)| {
                        MediaEntry::build()
                            .name(name.clone())
                            .mime(PictureType::packed(name).to_string())
                            .size(data.len() as u64)
                            .done()
                    })
                    .collect(),
            )
            .done()
    }
}

#[cfg(test)]
mod tests;
