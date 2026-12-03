//! The packed LosOS Office documents: `.paperx`, `.slidesx` and `.tmpltx`.
//!
//! A packed file is a single tar.xz (xz-compressed tar, produced with the
//! external `xz` binary like `.sheets`; see [`crate::sheets::archive`]) holding
//! everything in one file. Members are regular files only, in this order, mode
//! 0600, mtime 0, uid/gid 0:
//!
//! 1. `mimetype`: ASCII, no newline, one of `application/vnd.losos.paper+tar+xz`,
//!    `application/vnd.losos.slides+tar+xz`, `application/vnd.losos.tmplt+tar+xz`
//!    (see [`Kind::mimetype`]).
//! 2. `manifest.json`: `{"format":"losos-office","version":1,"kind":"paper"|
//!    "slides"|"tmplt","name":"<document name without extension>","media":
//!    [{"name":"image1.png","mime":"image/png","size":123}]}`; unknown fields
//!    are ignored for forward compatibility (see [`Manifest`]).
//! 3. `document.mdx`: the UTF-8 MDX, exactly the bytes a plain `.paper`,
//!    `.slides` or `.tmplt` holds.
//! 4. `media/<name>` for each picture, sorted by name; `<name>` is one safe
//!    file name component (see [`crate::office::store::valid_name`]). A
//!    picture's MIME type in the manifest comes from its extension (png, jpg,
//!    jpeg, gif, webp, svg, bmp, otherwise `application/octet-stream`).
//!
//! Unpacking is safe against hostile archives and refuses, never silently
//! skipping: absolute paths, any `..` component, backslashes, NUL, a member
//! outside the allowlist above, anything but a regular file, an entry over
//! its cap, a duplicate member, a short read, a `mimetype` that does not
//! match `manifest.kind`, `format`/`version` mismatch, a media set that does
//! not match the manifest, non-UTF-8 MDX, and expansion past the caps below.
//! `pack` validates the same rules on its input, so it can never write a file
//! `unpack` would refuse. A single leading `./` on a member name is stripped
//! first, as tar writers add it.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

/// A packed file is at most 64 MiB compressed input.
pub const MAX_PACKED: usize = 64 * 1024 * 1024;
/// No packed file may expand past 160 MiB total uncompressed, whatever its
/// header claims; passed as the cap to `xz_decompress_bytes` so expansion is
/// bounded while decompressing.
pub const MAX_EXTRACT: usize = 160 * 1024 * 1024;
/// `mimetype` + `manifest.json` + `document.mdx` + 1024 pictures.
pub const MAX_ENTRIES: usize = 1027;
/// The UTF-8 MDX document member `document.mdx`.
pub const MAX_DOCUMENT: usize = crate::office::import::MAX_MDX;
/// Each picture under `media/`, in bytes.
pub const MAX_MEDIA: u64 = crate::office::import::MAX_MEDIA as u64;

/// Largest picture count: total members minus `mimetype`, `manifest.json`
/// and `document.mdx`.
pub const MAX_MEDIA_ENTRIES: usize = MAX_ENTRIES - 3;
/// `mimetype` member size cap.
pub const MAX_MIMETYPE: u64 = 128;
/// `manifest.json` member size cap: 1 MiB.
pub const MAX_MANIFEST: u64 = 1024 * 1024;

const FORMAT: &str = "losos-office";
const VERSION: u32 = 1;

const MIMETYPE_MEMBER: &str = "mimetype";
const MANIFEST_MEMBER: &str = "manifest.json";
const DOCUMENT_MEMBER: &str = "document.mdx";
const MEDIA_PREFIX: &str = "media/";

/// Which native LosOS Office document a packed file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// `.paper` document, packed as `.paperx`.
    #[serde(rename = "paper")]
    Paper,
    /// `.slides` presentation, packed as `.slidesx`.
    #[serde(rename = "slides")]
    Slides,
    /// `.tmplt` template, packed as `.tmpltx`.
    #[serde(rename = "tmplt")]
    Template,
}

impl Kind {
    /// Packed extension `paperx`/`slidesx`/`tmpltx`, case-insensitive.
    pub fn from_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paperx" => Some(Kind::Paper),
            "slidesx" => Some(Kind::Slides),
            "tmpltx" => Some(Kind::Template),
            _ => None,
        }
    }

    /// Plain extension `paper`/`slides`/`tmplt`, case-insensitive.
    pub fn from_plain_ext(ext: &str) -> Option<Kind> {
        match ext.to_ascii_lowercase().as_str() {
            "paper" => Some(Kind::Paper),
            "slides" => Some(Kind::Slides),
            "tmplt" => Some(Kind::Template),
            _ => None,
        }
    }

    /// `paperx` / `slidesx` / `tmpltx`.
    pub fn packed_ext(self) -> &'static str {
        match self {
            Kind::Paper => "paperx",
            Kind::Slides => "slidesx",
            Kind::Template => "tmpltx",
        }
    }

    /// `paper` / `slides` / `tmplt`.
    pub fn plain_ext(self) -> &'static str {
        match self {
            Kind::Paper => "paper",
            Kind::Slides => "slides",
            Kind::Template => "tmplt",
        }
    }

    /// The `mimetype` member and cloud MIME type.
    pub fn mimetype(self) -> &'static str {
        match self {
            Kind::Paper => "application/vnd.losos.paper+tar+xz",
            Kind::Slides => "application/vnd.losos.slides+tar+xz",
            Kind::Template => "application/vnd.losos.tmplt+tar+xz",
        }
    }

    /// `paper` / `slides` / `tmplt`.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Paper => "paper",
            Kind::Slides => "slides",
            Kind::Template => "tmplt",
        }
    }
}

/// Whether `name` is a packed LosOS Office file, by extension.
pub fn is_packed(name: &str) -> bool {
    crate::office::extension(name).is_some_and(|ext| Kind::from_ext(&ext).is_some())
}

/// `manifest.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub kind: Kind,
    pub name: String,
    pub media: Vec<MediaEntry>,
}

/// One `media/<name>` picture listed in [`Manifest::media`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaEntry {
    pub name: String,
    pub mime: String,
    pub size: u64,
}

/// A packed document in memory: kind, name (no extension), UTF-8 MDX and
/// `(name, bytes)` pictures, sorted by name inside [`pack`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub kind: Kind,
    pub name: String,
    pub document: String,
    pub media: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("packed document is too large")]
    TooLarge,
    #[error("too many archive members")]
    TooManyEntries,
    #[error("unsafe archive member: {0}")]
    Unsafe(String),
    #[error("unexpected archive member: {0}")]
    Unexpected(String),
    #[error("archive member is not a regular file: {0}")]
    NotRegular(String),
    #[error("missing archive member: {0}")]
    Missing(&'static str),
    #[error("bad manifest: {0}")]
    BadManifest(String),
    #[error("invalid or unknown mimetype")]
    BadMimetype,
    #[error("mimetype does not match manifest kind")]
    KindMismatch,
    #[error("document.mdx is not valid UTF-8")]
    NotUtf8,
    #[error("xz: {0}")]
    Xz(String),
    #[error("tar: {0}")]
    Tar(String),
}

/// All three `mimetype` strings, for validity before kind matching.
const KNOWN_MIMETYPES: [&str; 3] = [
    "application/vnd.losos.paper+tar+xz",
    "application/vnd.losos.slides+tar+xz",
    "application/vnd.losos.tmplt+tar+xz",
];

/// `png`/`jpg`/`jpeg`/`gif`/`webp`/`svg`/`bmp`, else `application/octet-stream`.
fn media_mime(name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        _ => "application/octet-stream",
    }
}

/// Same style as `sheets::archive::tar_member`: regular file, mode 0600,
/// mtime 0, uid/gid 0.
fn tar_member(
    name: &str,
    data: &[u8],
    builder: &mut tar::Builder<Vec<u8>>,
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
        .map_err(|e| ArchiveError::Tar(e.to_string()))
}

fn valid_document_name(name: &str) -> bool {
    crate::office::store::valid_name(name)
}

/// Strips a single leading `./`, then refuses absolute paths, any `..`
/// component, backslashes, NUL and names that are not plain UTF-8.
fn safe_member_name(raw: &str) -> Result<String, ArchiveError> {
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
    let path = Path::new(name);
    if name.starts_with('/')
        || path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(ArchiveError::Unsafe(format!(
            "unsafe archive member {name:?}"
        )));
    }
    Ok(name.to_string())
}

/// Whether `name` is a safe single picture name inside `media/`: one plain
/// component, no `/`, no `..`, valid per `office::store::valid_name`.
pub fn valid_media_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && crate::office::store::valid_name(name)
}

/// Per-member size cap for an allowlisted member; `None` if not allowlisted.
fn member_cap(name: &str) -> Option<u64> {
    match name {
        MIMETYPE_MEMBER => Some(MAX_MIMETYPE),
        MANIFEST_MEMBER => Some(MAX_MANIFEST),
        DOCUMENT_MEMBER => Some(MAX_DOCUMENT as u64),
        _ => name
            .strip_prefix(MEDIA_PREFIX)
            .filter(|media| valid_media_name(media))
            .map(|_| MAX_MEDIA),
    }
}

/// Packs a document into tar.xz bytes, validating every rule `unpack` checks.
pub fn pack(p: &Package) -> Result<Vec<u8>, ArchiveError> {
    if !valid_document_name(&p.name) {
        return Err(ArchiveError::Unsafe(format!(
            "invalid document name {:?}",
            p.name
        )));
    }
    if p.document.len() > MAX_DOCUMENT {
        return Err(ArchiveError::TooLarge);
    }
    if p.media.len() > MAX_MEDIA_ENTRIES {
        return Err(ArchiveError::TooManyEntries);
    }
    for (name, data) in &p.media {
        if !valid_media_name(name) {
            return Err(ArchiveError::Unsafe(format!("invalid media name {name:?}")));
        }
        if data.len() as u64 > MAX_MEDIA {
            return Err(ArchiveError::TooLarge);
        }
    }
    let mut media: Vec<&(String, Vec<u8>)> = p.media.iter().collect();
    media.sort_by(|a, b| a.0.cmp(&b.0));
    for pair in media.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(ArchiveError::Unexpected(format!(
                "duplicate media name {:?}",
                pair[0].0
            )));
        }
    }

    let manifest = Manifest {
        format: FORMAT.to_string(),
        version: VERSION,
        kind: p.kind,
        name: p.name.clone(),
        media: media
            .iter()
            .map(|(name, data)| MediaEntry {
                name: name.to_string(),
                mime: media_mime(name).to_string(),
                size: data.len() as u64,
            })
            .collect(),
    };
    let manifest_bytes =
        serde_json::to_vec(&manifest).map_err(|e| ArchiveError::BadManifest(e.to_string()))?;

    let mut builder = tar::Builder::new(Vec::new());
    tar_member(MIMETYPE_MEMBER, p.kind.mimetype().as_bytes(), &mut builder)?;
    tar_member(MANIFEST_MEMBER, &manifest_bytes, &mut builder)?;
    tar_member(DOCUMENT_MEMBER, p.document.as_bytes(), &mut builder)?;
    for (name, data) in &media {
        tar_member(&format!("{MEDIA_PREFIX}{name}"), data, &mut builder)?;
    }
    let tar = builder
        .into_inner()
        .map_err(|e| ArchiveError::Tar(e.to_string()))?;
    crate::sheets::archive::xz_compress(&tar, MAX_EXTRACT, MAX_PACKED as u64)
        .map_err(ArchiveError::Xz)
}

/// Unpacks a packed document, applying every safety rule; nothing is skipped
/// silently and nothing is written to disk.
pub fn unpack(bytes: &[u8]) -> Result<Package, ArchiveError> {
    unpack_full(bytes).map(|(package, _)| package)
}

/// Like [`unpack`], but also returns the parsed `manifest.json`, including
/// each picture's `mime`.
pub fn unpack_full(bytes: &[u8]) -> Result<(Package, Manifest), ArchiveError> {
    if bytes.len() > MAX_PACKED {
        return Err(ArchiveError::TooLarge);
    }
    let tar_bytes = crate::sheets::archive::xz_decompress_bytes(bytes, MAX_EXTRACT)
        .map_err(ArchiveError::Xz)?;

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
        let raw_name = std::str::from_utf8(raw_bytes.as_ref())
            .map_err(|_| ArchiveError::Unsafe("archive member name is not UTF-8".to_string()))?;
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

    let mimetype = members
        .get(MIMETYPE_MEMBER)
        .ok_or(ArchiveError::Missing(MIMETYPE_MEMBER))?;
    let manifest_bytes = members
        .get(MANIFEST_MEMBER)
        .ok_or(ArchiveError::Missing(MANIFEST_MEMBER))?;
    let document_bytes = members
        .get(DOCUMENT_MEMBER)
        .ok_or(ArchiveError::Missing(DOCUMENT_MEMBER))?;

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

    let kind = manifest.kind;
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

    let document = std::str::from_utf8(document_bytes).map_err(|_| ArchiveError::NotUtf8)?;
    if document.len() > MAX_DOCUMENT {
        return Err(ArchiveError::TooLarge);
    }

    // The manifest media set and the `media/` members must match exactly.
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

    let package = Package {
        kind,
        name: manifest.name.clone(),
        document: document.to_string(),
        media,
    };
    Ok((package, manifest))
}

/// Unpacks `bytes`, swaps `document.mdx`, re-packs; kind, name and media are
/// kept.
pub fn replace_document(bytes: &[u8], document: &str) -> Result<Vec<u8>, ArchiveError> {
    let mut pkg = unpack(bytes)?;
    pkg.document = document.to_string();
    pack(&pkg)
}

/// `src="..."` attribute start; [`collect_pictures`] and [`rewrite_sources`]
/// scan for it literally.
const SRC_PREFIX: &str = "src=\"";

/// Whether `value` is a plain relative reference: not empty, not starting
/// with `/`, no `:` (no URL scheme, no Windows drive), no backslash, and no
/// `..` path component.
fn plain_relative(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains(':')
        && !value.contains('\\')
        && value.split('/').all(|part| part != "..")
}

/// Every picture `src="<value>"` in `document` whose value is a plain
/// relative name (see [`plain_relative`]), in order of first appearance,
/// duplicates removed. Whether the picture actually exists is the caller's
/// question. A single pass over `src="..."`, so a value that itself looks
/// like `src="..."` inside another is not rescanned.
pub fn collect_pictures(document: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = document;
    while let Some(at) = rest.find(SRC_PREFIX) {
        let after = &rest[at + SRC_PREFIX.len()..];
        let Some(end) = after.find('"') else { break };
        let value = &after[..end];
        if plain_relative(value) && !out.iter().any(|v| v == value) {
            out.push(value.to_string());
        }
        rest = &after[end + 1..];
    }
    out
}

/// `document` with every `src="<value>"` whose value is a key of `map`
/// replaced by `map`'s value. A single pass over `src="..."`, so a rewritten
/// value is never rewritten again; values not in `map` are left untouched.
pub fn rewrite_sources(document: &str, map: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(document.len());
    let mut rest = document;
    while let Some(at) = rest.find(SRC_PREFIX) {
        out.push_str(&rest[..at + SRC_PREFIX.len()]);
        let after = &rest[at + SRC_PREFIX.len()..];
        match after.find('"') {
            Some(end) => {
                let value = &after[..end];
                match map.get(value) {
                    Some(replacement) => out.push_str(replacement),
                    None => out.push_str(value),
                }
                out.push('"');
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// "x.png" numbered as "x (2).png", "x (3).png", …; a name without a
/// non-empty stem gets "name (n)".
fn numbered(name: &str, n: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{stem} ({n}).{ext}"),
        _ => format!("{name} ({n})"),
    }
}

/// `name`, or `name (2)`, `name (3)`, … until it is not in `used`.
fn unique_media_name(name: &str, used: &std::collections::BTreeSet<String>) -> String {
    if !used.contains(name) {
        return name.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = numbered(name, n);
        if !used.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}

/// Packs a plain `.paper`/`.slides`/`.tmplt` document into a packed
/// `.paperx`/`.slidesx`/`.tmpltx`.
///
/// Every `src="..."` picture [`collect_pictures`] finds is read through
/// `read_picture`; a picture that returns `None`, is over [`MAX_MEDIA`], or
/// whose last path component is not a valid media name is skipped and its
/// `src` left unchanged; at most [`MAX_MEDIA_ENTRIES`] pictures are packed.
/// A packed picture's name is its last path component; when two different
/// sources share a last component, later ones are numbered `stem (2).ext`,
/// `stem (3).ext`, …. `src` values are rewritten with [`rewrite_sources`] to
/// the archive names. `kind`, `name` (no extension) and the packed document
/// are then written with [`pack`].
pub fn pack_plain(
    kind: Kind,
    name: &str,
    document: &str,
    read_picture: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Vec<u8>, ArchiveError> {
    let mut media: Vec<(String, Vec<u8>)> = Vec::new();
    let mut used: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut rewrites = BTreeMap::new();
    for source in collect_pictures(document) {
        if media.len() >= MAX_MEDIA_ENTRIES {
            break;
        }
        let Some(data) = read_picture(&source) else {
            continue;
        };
        if data.len() as u64 > MAX_MEDIA {
            continue;
        }
        let last = source.rsplit('/').next().unwrap_or(&source);
        if !valid_media_name(last) {
            continue;
        }
        let archive_name = unique_media_name(last, &used);
        used.insert(archive_name.clone());
        media.push((archive_name.clone(), data));
        rewrites.insert(source.clone(), archive_name);
    }
    let document = rewrite_sources(document, &rewrites);
    pack(&Package {
        kind,
        name: name.to_string(),
        document,
        media,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tars arbitrary `(name, bytes, entry type)` entries and xz-compresses
    /// with `crate::sheets::archive::xz_compress`. Built by hand with
    /// `tar::Header::new_gnu`, `set_entry_type` and `set_link_name`.
    fn packed(entries: &[(&str, &[u8], tar::EntryType)]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, bytes, kind) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o600);
            header.set_mtime(0);
            header.set_uid(0);
            header.set_gid(0);
            header.set_entry_type(*kind);
            if *kind == tar::EntryType::Symlink {
                header.set_link_name("target").unwrap();
            }
            // Written straight into the header: `append_data` would refuse
            // the hostile names these tests need.
            let raw = name.as_bytes();
            header.as_gnu_mut().unwrap().name[..raw.len()].copy_from_slice(raw);
            header.set_cksum();
            builder.append(&header, *bytes).unwrap();
        }
        let tar = builder.into_inner().unwrap();
        crate::sheets::archive::xz_compress(&tar, usize::MAX, u64::MAX).unwrap()
    }

    /// A minimal valid packed document for `kind`, plus `extra` members.
    fn base(kind: Kind, extra: &[(&str, &[u8], tar::EntryType)]) -> Vec<u8> {
        let manifest = serde_json::json!({
            "format": "losos-office",
            "version": 1,
            "kind": kind.as_str(),
            "name": "Doc",
            "media": [],
        })
        .to_string();
        let mut entries: Vec<(&str, &[u8], tar::EntryType)> = vec![
            (
                "mimetype",
                kind.mimetype().as_bytes(),
                tar::EntryType::Regular,
            ),
            (
                "manifest.json",
                manifest.as_bytes(),
                tar::EntryType::Regular,
            ),
            ("document.mdx", b"hello", tar::EntryType::Regular),
        ];
        entries.extend_from_slice(extra);
        packed(&entries)
    }

    #[test]
    fn round_trip_per_kind() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        for kind in [Kind::Paper, Kind::Slides, Kind::Template] {
            let mut media = vec![("image1.png".to_string(), vec![1, 2, 3, 4])];
            if kind == Kind::Slides {
                // Two pictures for a presentation.
                media.push(("image2.png".to_string(), vec![9, 8, 7]));
                media.sort_by(|a, b| a.0.cmp(&b.0));
            }
            let pkg = Package {
                kind,
                name: "Report".to_string(),
                document: "# Title\n\nSome *MDX* text.\n".to_string(),
                media,
            };
            let bytes = pack(&pkg).unwrap();
            assert_eq!(unpack(&bytes).unwrap(), pkg);
        }
    }

    #[test]
    fn replace_document_keeps_media_and_name() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let pkg = Package {
            kind: Kind::Paper,
            name: "Keep".to_string(),
            document: "old".to_string(),
            media: vec![("image1.png".to_string(), vec![5, 6, 7])],
        };
        let bytes = pack(&pkg).unwrap();
        let out = replace_document(&bytes, "new document").unwrap();
        let back = unpack(&out).unwrap();
        assert_eq!(back.document, "new document");
        assert_eq!(back.name, pkg.name);
        assert_eq!(back.media, pkg.media);
        assert_eq!(back.kind, pkg.kind);
    }

    #[test]
    fn unpack_refuses_parent_component() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let bytes = base(Kind::Paper, &[("../evil", b"x", tar::EntryType::Regular)]);
        assert!(matches!(unpack(&bytes), Err(ArchiveError::Unsafe(_))));
    }

    #[test]
    fn unpack_refuses_absolute_path() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let bytes = base(Kind::Paper, &[("/etc/x", b"x", tar::EntryType::Regular)]);
        assert!(matches!(unpack(&bytes), Err(ArchiveError::Unsafe(_))));
    }

    #[test]
    fn unpack_refuses_symlink_member() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        // A symlink member `media/a.png`, built by hand.
        let bytes = base(
            Kind::Paper,
            &[("media/a.png", &[], tar::EntryType::Symlink)],
        );
        assert!(matches!(unpack(&bytes), Err(ArchiveError::NotRegular(_))));
    }

    #[test]
    fn unpack_refuses_unexpected_member() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let bytes = base(
            Kind::Paper,
            &[("script.sh", b"echo hi", tar::EntryType::Regular)],
        );
        assert!(matches!(unpack(&bytes), Err(ArchiveError::Unexpected(_))));
    }

    #[test]
    fn unpack_refuses_media_member_missing_from_manifest() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let bytes = base(
            Kind::Paper,
            &[("media/x.png", b"PNG", tar::EntryType::Regular)],
        );
        assert!(matches!(unpack(&bytes), Err(ArchiveError::Unexpected(_))));
    }

    #[test]
    fn unpack_refuses_mimetype_not_matching_kind() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let manifest = serde_json::json!({
            "format": "losos-office",
            "version": 1,
            "kind": "paper",
            "name": "Doc",
            "media": [],
        })
        .to_string();
        let bytes = packed(&[
            (
                "mimetype",
                Kind::Slides.mimetype().as_bytes(),
                tar::EntryType::Regular,
            ),
            (
                "manifest.json",
                manifest.as_bytes(),
                tar::EntryType::Regular,
            ),
            ("document.mdx", b"hello", tar::EntryType::Regular),
        ]);
        assert!(matches!(unpack(&bytes), Err(ArchiveError::KindMismatch)));
    }

    #[test]
    fn unpack_refuses_document_over_max_document() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let big = vec![b'x'; MAX_DOCUMENT + 1];
        let manifest = serde_json::json!({
            "format": "losos-office",
            "version": 1,
            "kind": "paper",
            "name": "Doc",
            "media": [],
        })
        .to_string();
        let bytes = packed(&[
            (
                "mimetype",
                Kind::Paper.mimetype().as_bytes(),
                tar::EntryType::Regular,
            ),
            (
                "manifest.json",
                manifest.as_bytes(),
                tar::EntryType::Regular,
            ),
            ("document.mdx", big.as_slice(), tar::EntryType::Regular),
        ]);
        assert!(matches!(unpack(&bytes), Err(ArchiveError::TooLarge)));
    }

    #[test]
    fn collect_pictures_finds_plain_relative_src_values() {
        let doc = concat!(
            "<img src=\"tent.png\"/> text src=\"images/camp.jpg\" ",
            "<img src=\"tent.png\"/>"
        );
        assert_eq!(
            collect_pictures(doc),
            vec!["tent.png".to_string(), "images/camp.jpg".to_string()]
        );
    }

    #[test]
    fn collect_pictures_skips_absolute_url_and_dotdot() {
        let doc = concat!(
            "<img src=\"/etc/passwd\"/>",
            "<img src=\"//evil.example/x.png\"/>",
            "<img src=\"https://example.com/x.png\"/>",
            "<img src=\"http://example.com/x.png\"/>",
            "<img src=\"data:image/png;base64,AAAA\"/>",
            "<img src=\"C:\\\\x.png\"/>",
            "<img src=\"../secret.png\"/>",
            "<img src=\"a/../../secret.png\"/>",
            "<img src=\"..\"/>",
            "<img src=\"\"/>",
            "<img src=\"keep.png\"/>"
        );
        assert_eq!(collect_pictures(doc), vec!["keep.png".to_string()]);
    }

    fn xz_available() -> bool {
        std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_ok()
    }

    #[test]
    fn pack_plain_collapses_nested_paths_and_rewrites_the_document() {
        if !xz_available() {
            return;
        }
        let doc = concat!(
            "# Trip\n\n",
            "<img src=\"images/tent.png\"/>\n",
            "<img src=\"photos/camp.jpg\"/>\n"
        );
        let mut asked = Vec::new();
        let bytes = pack_plain(Kind::Paper, "Trip", doc, &mut |value| {
            asked.push(value.to_string());
            Some(vec![value.len() as u8; 4])
        })
        .unwrap();
        assert!(asked.contains(&"images/tent.png".to_string()));
        assert!(asked.contains(&"photos/camp.jpg".to_string()));
        let pkg = unpack(&bytes).unwrap();
        // Nested `images/tent.png` collapses to `tent.png`.
        assert_eq!(pkg.media.len(), 2);
        assert!(pkg.media.iter().any(|(n, _)| n == "tent.png"), "{pkg:?}");
        assert!(pkg.media.iter().any(|(n, _)| n == "camp.jpg"), "{pkg:?}");
        // The document is rewritten to the archive names.
        assert!(
            pkg.document.contains("src=\"tent.png\""),
            "{}",
            pkg.document
        );
        assert!(
            pkg.document.contains("src=\"camp.jpg\""),
            "{}",
            pkg.document
        );
        assert!(!pkg.document.contains("images/"), "{}", pkg.document);
        assert!(!pkg.document.contains("photos/"), "{}", pkg.document);
    }

    #[test]
    fn pack_plain_leaves_a_missing_picture_as_is() {
        if !xz_available() {
            return;
        }
        let doc = "<img src=\"here.png\"/><img src=\"gone.png\"/>";
        let bytes = pack_plain(Kind::Paper, "Doc", doc, &mut |value| {
            (value == "here.png").then(|| vec![1, 2, 3])
        })
        .unwrap();
        let pkg = unpack(&bytes).unwrap();
        assert_eq!(pkg.media, vec![("here.png".to_string(), vec![1, 2, 3])]);
        // The missing picture is left as is.
        assert!(
            pkg.document.contains("src=\"gone.png\""),
            "{}",
            pkg.document
        );
        assert!(
            pkg.document.contains("src=\"here.png\""),
            "{}",
            pkg.document
        );
    }

    #[test]
    fn pack_plain_numbers_two_sources_sharing_a_last_component() {
        if !xz_available() {
            return;
        }
        let doc = concat!("<img src=\"a/x.png\"/>\n", "<img src=\"b/x.png\"/>");
        let bytes = pack_plain(Kind::Slides, "Deck", doc, &mut |value| {
            Some(if value == "a/x.png" { vec![1] } else { vec![2] })
        })
        .unwrap();
        let pkg = unpack(&bytes).unwrap();
        // `a/x.png` and `b/x.png` become `x.png` and `x (2).png`.
        assert_eq!(
            pkg.media,
            vec![
                ("x (2).png".to_string(), vec![2]),
                ("x.png".to_string(), vec![1]),
            ]
        );
        assert!(pkg.document.contains("src=\"x.png\""), "{}", pkg.document);
        assert!(
            pkg.document.contains("src=\"x (2).png\""),
            "{}",
            pkg.document
        );
    }

    #[test]
    fn rewrite_sources_is_a_single_pass() {
        let mut map = BTreeMap::new();
        map.insert("images/tent.png".to_string(), "tent.png".to_string());
        map.insert("tent.png".to_string(), "renamed.png".to_string());
        // A key that would match a rewritten value is not applied again.
        map.insert("a.png".to_string(), "src=\"b.png\"".to_string());
        map.insert("b.png".to_string(), "c.png".to_string());
        let doc = concat!(
            "<img src=\"images/tent.png\"/>",
            "<img src=\"tent.png\"/>",
            "<img src=\"a.png\"/>",
            "<img src=\"missing.png\"/>"
        );
        assert_eq!(
            rewrite_sources(doc, &map),
            concat!(
                "<img src=\"tent.png\"/>",
                "<img src=\"renamed.png\"/>",
                "<img src=\"src=\"b.png\"\"/>",
                "<img src=\"missing.png\"/>"
            )
        );
    }

    #[test]
    fn rewrite_sources_leaves_everything_else_alone() {
        let map = BTreeMap::from([("x.png".to_string(), "y.png".to_string())]);
        let doc = "no sources here; src=\"x.png\" unquoted; src=\"x.png";
        // Only a complete `src="..."` attribute is rewritten; an unterminated
        // one at the end is left as it is.
        assert_eq!(
            rewrite_sources(doc, &map),
            "no sources here; src=\"y.png\" unquoted; src=\"x.png"
        );
        assert_eq!(rewrite_sources("src=\"x.png\"", &map), "src=\"y.png\"");
    }
}
