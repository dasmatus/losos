//! The members read out of a packed document, checked one by one as they
//! come and then against the manifest.

use super::{ArchiveError, Kind, Manifest, MemberName, Package, PackageLimits};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The members of one packed document so far.
#[derive(Debug, Default)]
pub struct Unpacked {
    members: BTreeMap<String, Vec<u8>>,
    count: usize,
    total: usize,
}

impl Unpacked {
    /// Check the next member by name, type and size before it is read.
    /// Answers the name to [`Self::keep`] it under.
    /// # Errors
    /// When the member may not be in a packed document.
    pub fn admit(&mut self, raw: &[u8], regular: bool, size: u64) -> Result<String, ArchiveError> {
        self.count += 1;
        if self.count > PackageLimits::entries() {
            return Err(ArchiveError::TooManyEntries);
        }
        if raw.contains(&0) {
            return Err(ArchiveError::Unsafe(
                "archive member contains NUL".to_string(),
            ));
        }
        if raw.contains(&b'\\') {
            return Err(ArchiveError::Unsafe(
                "archive member contains a backslash".to_string(),
            ));
        }
        let raw_name = core::str::from_utf8(raw)
            .map_err(|_| ArchiveError::Unsafe("archive member name is not UTF-8".to_string()))?;
        let name = MemberName::safe(raw_name)?;
        if !regular {
            return Err(ArchiveError::NotRegular(name));
        }
        let cap = MemberName::cap(&name).ok_or_else(|| ArchiveError::Unexpected(name.clone()))?;
        if size > cap {
            return Err(ArchiveError::TooLarge);
        }
        if self.members.contains_key(&name) {
            return Err(ArchiveError::Unexpected(format!(
                "duplicate archive member {name:?}"
            )));
        }
        Ok(name)
    }

    /// Keep an admitted member's bytes; `size` is what its header claimed.
    /// # Errors
    /// When the length is not `size` or the document expands too far.
    pub fn keep(&mut self, name: String, size: u64, data: Vec<u8>) -> Result<(), ArchiveError> {
        if data.len() as u64 != size {
            return Err(ArchiveError::Unexpected(format!(
                "archive member {name} changed length"
            )));
        }
        self.total += data.len();
        if self.total > PackageLimits::extract() {
            return Err(ArchiveError::TooLarge);
        }
        self.members.insert(name, data);
        Ok(())
    }

    /// The document these members make, and its manifest.
    /// # Errors
    /// When a member is missing or does not match the manifest.
    pub fn document(&self) -> Result<(Package, Manifest), ArchiveError> {
        let mimetype = self.member(MemberName::mimetype())?;
        let manifest_bytes = self.member(MemberName::manifest())?;
        let manifest = Manifest::read(manifest_bytes)?;
        let kind = manifest.kind();
        Self::check_mimetype(mimetype, kind)?;
        let document_bytes = self.member(MemberName::document(kind))?;
        if self.members.contains_key(MemberName::other_document(kind)) {
            return Err(ArchiveError::Unexpected(
                MemberName::other_document(kind).to_string(),
            ));
        }
        let document = core::str::from_utf8(document_bytes).map_err(|_| ArchiveError::NotUtf8)?;
        if document.len() > PackageLimits::document(kind) {
            return Err(ArchiveError::TooLarge);
        }
        let media = self.media(&manifest)?;
        let package = Package {
            kind,
            name: manifest.name().clone(),
            document: document.to_string(),
            media,
        };
        Ok((package, manifest))
    }

    fn member(&self, name: &'static str) -> Result<&Vec<u8>, ArchiveError> {
        self.members.get(name).ok_or(ArchiveError::Missing(name))
    }

    /// The `mimetype` member: plain ASCII, known, and the manifest's kind's.
    fn check_mimetype(mimetype: &[u8], kind: Kind) -> Result<(), ArchiveError> {
        let mimetype = core::str::from_utf8(mimetype).map_err(|_| ArchiveError::BadMimetype)?;
        if !Kind::knows_mimetype(mimetype) {
            return Err(ArchiveError::BadMimetype);
        }
        if mimetype != kind.mimetype() {
            return Err(ArchiveError::KindMismatch);
        }
        Ok(())
    }

    /// The manifest media set and the `media/` members must match exactly.
    fn media(&self, manifest: &Manifest) -> Result<Vec<(String, Vec<u8>)>, ArchiveError> {
        let mut listed: Vec<&str> = manifest
            .media()
            .iter()
            .map(|entry| entry.name().as_str())
            .collect();
        listed.sort_unstable();
        let have: Vec<(&str, &Vec<u8>)> = self
            .members
            .iter()
            .filter_map(|(name, data)| {
                let picture = name.strip_prefix(MemberName::media_prefix())?;
                Some((picture, data))
            })
            .collect();
        if !listed.iter().eq(have.iter().map(|(name, _)| name)) {
            return Err(ArchiveError::Unexpected(
                "media members do not match the manifest".to_string(),
            ));
        }
        for entry in manifest.media() {
            let member = self
                .members
                .get(&MemberName::media(entry.name()))
                .ok_or_else(|| {
                    ArchiveError::Unexpected(format!("media member {:?} is missing", entry.name()))
                })?;
            if entry.size() != member.len() as u64 {
                return Err(ArchiveError::BadManifest(format!(
                    "media {:?} size does not match",
                    entry.name()
                )));
            }
        }
        Ok(have
            .into_iter()
            .map(|(name, data)| (name.to_string(), data.clone()))
            .collect())
    }
}
