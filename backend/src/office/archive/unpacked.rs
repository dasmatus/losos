//! The checks of an unpacked document: its members, manifest, mimetype
//! and media.

use super::{
    member_cap, safe_member_name, valid_document_name, valid_media_name, ArchiveError, Kind,
    Manifest, FORMAT, KNOWN_MIMETYPES, MAX_ENTRIES, MAX_EXTRACT, MEDIA_PREFIX, VERSION,
};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};

/// The steps of [`super::unpack_full`].
pub(super) struct Unpacked;

impl Unpacked {
    /// Every member of the tar, each checked by name, type and size.
    pub(super) fn members(tar_bytes: Vec<u8>) -> Result<BTreeMap<String, Vec<u8>>, ArchiveError> {
        let mut members: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let mut count = 0usize;
        let mut total = 0usize;
        let mut archive = tar::Archive::new(Cursor::new(tar_bytes));
        let entries = archive
            .entries()
            .map_err(|e| ArchiveError::Tar(e.to_string()))?;
        for entry in entries {
            let mut entry = entry.map_err(|e| ArchiveError::Tar(e.to_string()))?;
            count += 1;
            if count > MAX_ENTRIES {
                return Err(ArchiveError::TooManyEntries);
            }
            let raw_bytes = entry.path_bytes();
            if raw_bytes.contains(&0) {
                return Err(ArchiveError::Unsafe(
                    "archive member contains NUL".to_string(),
                ));
            }
            if raw_bytes.contains(&b'\\') {
                return Err(ArchiveError::Unsafe(
                    "archive member contains a backslash".to_string(),
                ));
            }
            let raw_name = std::str::from_utf8(raw_bytes.as_ref()).map_err(|_| {
                ArchiveError::Unsafe("archive member name is not UTF-8".to_string())
            })?;
            let name = safe_member_name(raw_name)?;
            if !entry.header().entry_type().is_file() {
                return Err(ArchiveError::NotRegular(name));
            }
            let cap = member_cap(&name).ok_or_else(|| ArchiveError::Unexpected(name.clone()))?;
            let size = entry.size();
            if size > cap {
                return Err(ArchiveError::TooLarge);
            }
            if members.contains_key(&name) {
                return Err(ArchiveError::Unexpected(format!(
                    "duplicate archive member {name:?}"
                )));
            }
            let mut data = Vec::new();
            entry
                .read_to_end(&mut data)
                .map_err(|e| ArchiveError::Tar(e.to_string()))?;
            if data.len() as u64 != size {
                return Err(ArchiveError::Unexpected(format!(
                    "archive member {name} changed length"
                )));
            }
            total += data.len();
            if total > MAX_EXTRACT {
                return Err(ArchiveError::TooLarge);
            }
            members.insert(name, data);
        }
        Ok(members)
    }

    /// The manifest, its format, version and names checked.
    pub(super) fn manifest(manifest_bytes: &[u8]) -> Result<Manifest, ArchiveError> {
        let manifest: Manifest = serde_json::from_slice(manifest_bytes)
            .map_err(|e| ArchiveError::BadManifest(e.to_string()))?;
        if manifest.format != FORMAT {
            return Err(ArchiveError::BadManifest(format!(
                "format is {:?}, not {FORMAT:?}",
                manifest.format
            )));
        }
        if manifest.version != VERSION {
            return Err(ArchiveError::BadManifest(format!(
                "version is {}, not {VERSION}",
                manifest.version
            )));
        }
        if !valid_document_name(&manifest.name) {
            return Err(ArchiveError::BadManifest(format!(
                "invalid document name {:?}",
                manifest.name
            )));
        }
        for m in &manifest.media {
            if !valid_media_name(&m.name) {
                return Err(ArchiveError::BadManifest(format!(
                    "invalid media name {:?}",
                    m.name
                )));
            }
        }
        Ok(manifest)
    }

    /// The `mimetype` member: plain ASCII, known, and the manifest's kind's.
    pub(super) fn check_mimetype(mimetype: &[u8], kind: Kind) -> Result<(), ArchiveError> {
        let mimetype = std::str::from_utf8(mimetype).map_err(|_| ArchiveError::BadMimetype)?;
        if !mimetype.is_ascii()
            || mimetype.contains('\n')
            || mimetype.contains('\r')
            || mimetype.contains('\0')
        {
            return Err(ArchiveError::BadMimetype);
        }
        if !KNOWN_MIMETYPES.contains(&mimetype) {
            return Err(ArchiveError::BadMimetype);
        }
        if mimetype != kind.mimetype() {
            return Err(ArchiveError::KindMismatch);
        }
        Ok(())
    }

    /// The manifest media set and the `media/` members must match exactly.
    pub(super) fn media(
        members: &BTreeMap<String, Vec<u8>>,
        manifest: &Manifest,
    ) -> Result<Vec<(String, Vec<u8>)>, ArchiveError> {
        let mut listed: Vec<String> = manifest.media.iter().map(|m| m.name.clone()).collect();
        listed.sort();
        let have: Vec<String> = members
            .keys()
            .filter_map(|k| k.strip_prefix(MEDIA_PREFIX).map(str::to_string))
            .collect();
        if listed != have {
            return Err(ArchiveError::Unexpected(
                "media members do not match the manifest".to_string(),
            ));
        }
        for m in &manifest.media {
            let member = members
                .get(&format!("{MEDIA_PREFIX}{}", m.name))
                .ok_or_else(|| {
                    ArchiveError::Unexpected(format!("media member {:?} is missing", m.name))
                })?;
            if m.size != member.len() as u64 {
                return Err(ArchiveError::BadManifest(format!(
                    "media {:?} size does not match",
                    m.name
                )));
            }
        }
        let media = have
            .iter()
            .map(|name| {
                let data = members
                    .get(&format!("{MEDIA_PREFIX}{name}"))
                    .cloned()
                    .unwrap_or_default();
                (name.clone(), data)
            })
            .collect();
        Ok(media)
    }
}
