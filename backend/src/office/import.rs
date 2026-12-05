//! Prepare legacy Office documents for import into native LosOS formats.
//!
//! The backend only opens the ZIP, selects the parts that carry structure and
//! normalizes their XML into HTML-compatible custom elements. The browser does
//! the semantic conversion with `DOMParser`; no legacy office engine is used.

use crate::office::capabilities::Capabilities;
use crate::office::store::{CreateMode, OfficeStore, StoreError};
use base64::Engine;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use zip::result::ZipError;
use zip::ZipArchive;

/// A source package larger than this is refused before it is opened; this is
/// the compressed source file size.
pub const MAX_PACKAGE: usize = 64 * 1024 * 1024;
/// Entries in the ZIP central directory a package may have.
pub const MAX_ENTRIES: usize = 4096;
/// One XML part, uncompressed.
pub const MAX_PART: u64 = 16 * 1024 * 1024;
/// One media file inside that document; one picture, uncompressed.
pub const MAX_MEDIA: usize = 32 * 1024 * 1024;
/// All pictures in one package together, uncompressed.
pub const MAX_MEDIA_TOTAL: usize = 64 * 1024 * 1024;
/// Everything read from one package, uncompressed.
pub const MAX_UNCOMPRESSED: u64 = 128 * 1024 * 1024;
/// An entry that expands past `RATIO_FLOOR` bytes may expand at most `MAX_RATIO`
/// times its compressed size.
pub const MAX_RATIO: u64 = 100;
/// An entry expanding past this many bytes is checked against `MAX_RATIO`.
pub const RATIO_FLOOR: u64 = 1024 * 1024;
/// The consolidated document sent to the browser is bounded as well; pictures
/// travel base64 in it.
pub const MAX_HTML: usize = 128 * 1024 * 1024;
/// The same limit `losos-mdx` applies to a source before it is parsed.
pub const MAX_MDX: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    #[error("office file .{0} is not a supported import format")]
    Unsupported(String),
    #[error("office package is over the 64 MiB limit")]
    PackageTooLarge,
    #[error("consolidated HTML is over the 128 MiB limit")]
    HtmlTooLarge,
    #[error("media file {0} is over the 32 MiB limit")]
    MediaTooLarge(String),
    #[error("office package has more than 4096 entries")]
    TooManyEntries,
    #[error("office part {0} is over the 16 MiB limit")]
    PartTooLarge(String),
    #[error("the pictures in the office package are over 64 MiB together")]
    MediaTotalTooLarge,
    #[error("office package expands past 128 MiB")]
    ExpandsTooFar,
    #[error("office part {0} expands too far for its compressed size")]
    SuspiciousRatio(String),
    #[error("media file name {0} is not safe")]
    InvalidMediaName(String),
    #[error("media file {0} is not valid base64")]
    InvalidMedia(String),
    #[error("final MDX is over the 1 MiB limit")]
    BodyTooLarge,
    #[error("the converted document is empty")]
    EmptyBody,
    #[error("the converted document still contains raw Office markup")]
    RawMarkup,
    #[error("the old lossy import notice is not a converted document")]
    LossyNotice,
    #[error("office package is not a readable ZIP: {0}")]
    BadPackage(String),
    #[error("office part {0} is not valid UTF-8")]
    BadPart(String),
    #[error("office package is missing {0}")]
    MissingPart(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedOffice {
    pub name: String,
    pub target: String,
    pub html: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CreateError {
    #[error(transparent)]
    Import(#[from] ImportError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Archive(#[from] crate::office::archive::ArchiveError),
}

/// Check the body before anything is written. The browser has already run
/// `parseMdx`; the server repeats the limits and refuses the old lossy output
/// so a bug in the page cannot create a broken document.
pub fn validate_body(body: &str) -> Result<(), ImportError> {
    if body.len() > MAX_MDX {
        return Err(ImportError::BodyTooLarge);
    }
    if body.trim().is_empty() {
        return Err(ImportError::EmptyBody);
    }
    if body.contains("Imported from ") && body.contains("Formatting was not preserved.") {
        return Err(ImportError::LossyNotice);
    }
    // A namespace survived normalization: the document was not converted.
    if body.contains("<w-t") || body.contains("<a-t") || body.contains("<text-p") {
        return Err(ImportError::RawMarkup);
    }
    Ok(())
}

/// Create a packed native document. The body is validated, the media map is
/// decoded (names go in unchanged; every picture lives inside the archive),
/// and a single `.paperx`/`.slidesx` file is created with
/// [`CreateMode::Unique`]. No sibling picture files are written. Returns the
/// new file id and name.
pub fn create_imported(
    store: &dyn OfficeStore,
    user: &str,
    file_id: &str,
    source_name: &str,
    body: &str,
    media: &BTreeMap<String, String>,
) -> Result<(String, String), CreateError> {
    validate_body(body)?;
    let media_files = decode_media(media)?;
    let ext = crate::office::extension(source_name).unwrap_or_default();
    let target = Capabilities::native()
        .action(&ext)
        .and_then(|a| a.import_target)
        .unwrap_or("paper");
    let kind = if target == "slides" {
        crate::office::archive::Kind::Slides
    } else {
        crate::office::archive::Kind::Paper
    };
    let created_name = native_name(source_name, target);
    let stem = stem_without_extension(&created_name);
    let packed = crate::office::archive::pack(&crate::office::archive::Package {
        kind,
        name: stem.to_string(),
        document: body.to_string(),
        media: media_files,
    })?;
    let (id, info) = store.create(user, file_id, &created_name, &packed, CreateMode::Unique)?;
    Ok((id, info.name))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Part {
    path: String,
    content: String,
    main: bool,
    sheet: Option<String>,
    slide: Option<String>,
}

impl Part {
    fn template(path: &str, content: String) -> Self {
        Self {
            path: path.to_string(),
            content,
            main: false,
            sheet: None,
            slide: None,
        }
    }

    fn main(path: &str, content: String) -> Self {
        Self {
            path: path.to_string(),
            content,
            main: true,
            sheet: None,
            slide: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Media {
    path: String,
    name: String,
    mime: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Default)]
struct Selection {
    parts: Vec<Part>,
    media: Vec<Media>,
}

/// Running totals for one `select_parts` call.
#[derive(Debug, Default)]
struct Budget {
    /// Uncompressed bytes read from the package so far.
    read: u64,
    /// Uncompressed picture bytes selected so far.
    media: usize,
}

/// One consolidated HTML document for `name`, with no side effects.
pub fn prepare_office_import(name: &str, bytes: &[u8]) -> Result<PreparedOffice, ImportError> {
    if bytes.len() > MAX_PACKAGE {
        return Err(ImportError::PackageTooLarge);
    }
    let ext = crate::office::extension(name).unwrap_or_default();
    let target = Capabilities::native()
        .action(&ext)
        .and_then(|a| a.import_target)
        .unwrap_or("paper")
        .to_string();
    let mut selection = select_parts(&ext, bytes)?;
    let html = render_html(name, &ext, &target, &mut selection)?;
    if html.len() > MAX_HTML {
        return Err(ImportError::HtmlTooLarge);
    }
    Ok(PreparedOffice {
        name: name.to_string(),
        target,
        html,
    })
}

/// The packed name a converted document gets: `<stem>.paperx`, or
/// `<stem>.slidesx` for `target == "slides"`. A taken name is numbered by
/// the store's `CreateMode::Unique`.
pub fn native_name(name: &str, target: &str) -> String {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let ext = if target == "slides" {
        crate::office::archive::Kind::Slides.packed_ext()
    } else {
        crate::office::archive::Kind::Paper.packed_ext()
    };
    format!("{stem}.{ext}")
}

/// `name` without its last extension, if any.
fn stem_without_extension(name: &str) -> &str {
    name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name)
}

/// Decode and validate the media map the browser sends with a converted body.
pub fn decode_media(
    media: &BTreeMap<String, String>,
) -> Result<Vec<(String, Vec<u8>)>, ImportError> {
    let mut out = Vec::with_capacity(media.len());
    let mut total: usize = 0;
    for (name, encoded) in media {
        if !safe_basename(name) {
            return Err(ImportError::InvalidMediaName(name.clone()));
        }
        // An encoded string this long cannot decode within the per-file cap.
        if encoded.len() > MAX_MEDIA / 3 * 4 + 4 {
            return Err(ImportError::MediaTooLarge(name.clone()));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded.as_bytes())
            .map_err(|_| ImportError::InvalidMedia(name.clone()))?;
        if bytes.len() > MAX_MEDIA {
            return Err(ImportError::MediaTooLarge(name.clone()));
        }
        total = total.saturating_add(bytes.len());
        if total > MAX_MEDIA_TOTAL {
            return Err(ImportError::MediaTotalTooLarge);
        }
        out.push((name.clone(), bytes));
    }
    Ok(out)
}

fn select_parts(ext: &str, bytes: &[u8]) -> Result<Selection, ImportError> {
    const ZIP_FORMATS: &[&str] = &[
        "docx", "docm", "dotx", "xlsx", "xlsm", "xlsb", "pptx", "pptm", "ppsx", "odt", "ods",
        "odp", "odg",
    ];
    if !ZIP_FORMATS.contains(&ext) {
        if matches!(ext, "txt" | "csv" | "md" | "markdown") {
            let text = String::from_utf8_lossy(bytes);
            let mut selection = Selection::default();
            selection
                .parts
                .push(Part::main("text/plain", escape_html_text(&text)));
            return Ok(selection);
        }
        return Err(ImportError::Unsupported(ext.to_string()));
    }
    let mut zip =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| ImportError::BadPackage(e.to_string()))?;
    if zip.len() > MAX_ENTRIES {
        return Err(ImportError::TooManyEntries);
    }
    let mut budget = Budget::default();
    match ext {
        "docx" | "docm" | "dotx" => select_docx(&mut zip, &mut budget),
        "xlsx" | "xlsm" | "xlsb" => select_xlsx(&mut zip, &mut budget),
        "pptx" | "pptm" | "ppsx" => select_pptx(&mut zip, &mut budget),
        _ => select_odf(&mut zip, &mut budget),
    }
}

fn select_docx(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut Budget,
) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    for path in [
        "word/styles.xml",
        "word/numbering.xml",
        "word/_rels/document.xml.rels",
    ] {
        add_template(zip, &mut out, path, budget)?;
    }
    add_main(zip, &mut out, "word/document.xml", budget)?;
    for path in [
        "word/footnotes.xml",
        "word/endnotes.xml",
        "word/comments.xml",
        "word/commentsExtended.xml",
    ] {
        add_template(zip, &mut out, path, budget)?;
    }
    let names = entry_names(zip)?;
    let mut headers: Vec<String> = names
        .iter()
        .filter(|n| {
            numbered_part(n, "word/header", ".xml") || numbered_part(n, "word/footer", ".xml")
        })
        .cloned()
        .collect();
    headers.sort_by_key(|n| n.clone());
    for path in headers {
        add_template(zip, &mut out, &path, budget)?;
    }
    add_media(zip, &mut out, "word/media/", &names, budget)?;
    Ok(out)
}

fn select_xlsx(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut Budget,
) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    add_template(zip, &mut out, "xl/workbook.xml", budget)?;
    add_template(zip, &mut out, "xl/_rels/workbook.xml.rels", budget)?;
    add_template(zip, &mut out, "xl/sharedStrings.xml", budget)?;
    add_template(zip, &mut out, "xl/styles.xml", budget)?;

    let workbook = read_required(zip, "xl/workbook.xml", budget)?;
    let rels = read_text(zip, "xl/_rels/workbook.xml.rels", budget)?.unwrap_or_default();
    let rels = relationships(&rels);
    for tag in tags_named(&workbook, "sheet") {
        let Some(name) = attr(&tag, "name") else {
            continue;
        };
        let Some(id) = attr(&tag, "r:id") else {
            continue;
        };
        let Some(target) = rels.get(&id) else {
            continue;
        };
        let Some(path) = resolve_relative("xl", target) else {
            continue;
        };
        if !path.starts_with("xl/worksheets/") || !path.ends_with(".xml") {
            continue;
        }
        let content =
            read_text(zip, &path, budget)?.ok_or_else(|| ImportError::MissingPart(path.clone()))?;
        let mut part = Part::main(&path, content);
        part.sheet = Some(name);
        out.parts.push(part);
    }
    if !out.parts.iter().any(|p| p.main) {
        return Err(ImportError::MissingPart("xl/worksheets".to_string()));
    }

    let names = entry_names(zip)?;
    let mut drawings: Vec<String> = names
        .iter()
        .filter(|n| n.starts_with("xl/drawings/") && n.ends_with(".xml") && safe_zip_path(n))
        .cloned()
        .collect();
    drawings.sort();
    for path in drawings {
        add_template(zip, &mut out, &path, budget)?;
    }
    add_media(zip, &mut out, "xl/media/", &names, budget)?;
    Ok(out)
}

fn select_pptx(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut Budget,
) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    add_template(zip, &mut out, "ppt/presentation.xml", budget)?;
    add_template(zip, &mut out, "ppt/_rels/presentation.xml.rels", budget)?;

    let presentation = read_required(zip, "ppt/presentation.xml", budget)?;
    let rels = read_text(zip, "ppt/_rels/presentation.xml.rels", budget)?.unwrap_or_default();
    let rels = relationships(&rels);
    let mut slides = Vec::new();
    for tag in tags_named(&presentation, "sldId") {
        let Some(id) = attr(&tag, "r:id") else {
            continue;
        };
        let Some(target) = rels.get(&id) else {
            continue;
        };
        let Some(path) = resolve_relative("ppt", target) else {
            continue;
        };
        if !path.starts_with("ppt/slides/") || !path.ends_with(".xml") {
            continue;
        }
        slides.push(path);
    }
    if slides.is_empty() {
        return Err(ImportError::MissingPart("ppt/slides".to_string()));
    }

    let names = entry_names(zip)?;
    for slide in &slides {
        let rels_path = slide_rels_path(slide);
        add_template(zip, &mut out, &rels_path, budget)?;
    }
    for (index, path) in slides.iter().enumerate() {
        let content =
            read_text(zip, path, budget)?.ok_or_else(|| ImportError::MissingPart(path.clone()))?;
        let mut part = Part::main(path, content);
        part.slide = Some((index + 1).to_string());
        out.parts.push(part);
    }
    for prefix in [
        "ppt/slideLayouts/",
        "ppt/slideMasters/",
        "ppt/notesSlides/",
        "ppt/charts/",
    ] {
        let mut paths: Vec<String> = names
            .iter()
            .filter(|n| n.starts_with(prefix) && n.ends_with(".xml") && safe_zip_path(n))
            .cloned()
            .collect();
        paths.sort();
        for path in paths {
            add_template(zip, &mut out, &path, budget)?;
        }
    }
    add_media(zip, &mut out, "ppt/media/", &names, budget)?;
    Ok(out)
}

fn select_odf(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut Budget,
) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    for path in ["styles.xml", "meta.xml", "META-INF/manifest.xml"] {
        add_template(zip, &mut out, path, budget)?;
    }
    add_main(zip, &mut out, "content.xml", budget)?;
    let names = entry_names(zip)?;
    add_media(zip, &mut out, "Pictures/", &names, budget)?;
    Ok(out)
}

fn add_template(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    path: &str,
    budget: &mut Budget,
) -> Result<(), ImportError> {
    if let Some(content) = read_text(zip, path, budget)? {
        out.parts.push(Part::template(path, content));
    }
    Ok(())
}

fn add_main(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    path: &str,
    budget: &mut Budget,
) -> Result<(), ImportError> {
    let content = read_required(zip, path, budget)?;
    out.parts.push(Part::main(path, content));
    Ok(())
}

fn add_media(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    prefix: &str,
    names: &[String],
    budget: &mut Budget,
) -> Result<(), ImportError> {
    let mut paths: Vec<String> = names
        .iter()
        .filter(|n| n.starts_with(prefix) && safe_zip_path(n) && safe_basename(&n[prefix.len()..]))
        .cloned()
        .collect();
    paths.sort();
    for path in paths {
        let mut file = zip
            .by_name(&path)
            .map_err(|e| ImportError::BadPackage(e.to_string()))?;
        let bytes = read_media_entry(&mut file, &path, MAX_MEDIA as u64, budget)?;
        budget.media = budget.media.saturating_add(bytes.len());
        if budget.media > MAX_MEDIA_TOTAL {
            return Err(ImportError::MediaTotalTooLarge);
        }
        let name = path[prefix.len()..].to_string();
        out.media.push(Media {
            name: name.clone(),
            path,
            mime: mime_for(&name),
            bytes,
        });
    }
    Ok(())
}

fn read_text(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    path: &str,
    budget: &mut Budget,
) -> Result<Option<String>, ImportError> {
    let mut file = match zip.by_name(path) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(ImportError::BadPackage(e.to_string())),
    };
    let bytes = read_entry(&mut file, path, MAX_PART, budget)?;
    let text = String::from_utf8(bytes).map_err(|_| ImportError::BadPart(path.to_string()))?;
    Ok(Some(text))
}

fn read_required(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    path: &str,
    budget: &mut Budget,
) -> Result<String, ImportError> {
    read_text(zip, path, budget)?.ok_or_else(|| ImportError::MissingPart(path.to_string()))
}

/// Read one entry with a hard byte bound, never trusting the header size, and
/// charge the bytes read against `budget`. Over-cap entries are `PartTooLarge`.
fn read_entry(
    file: &mut zip::read::ZipFile<'_, Cursor<&[u8]>>,
    path: &str,
    cap: u64,
    budget: &mut Budget,
) -> Result<Vec<u8>, ImportError> {
    read_entry_capped(file, path, cap, budget, ImportError::PartTooLarge)
}

/// `read_entry` for pictures: over-cap entries are `MediaTooLarge`.
fn read_media_entry(
    file: &mut zip::read::ZipFile<'_, Cursor<&[u8]>>,
    path: &str,
    cap: u64,
    budget: &mut Budget,
) -> Result<Vec<u8>, ImportError> {
    read_entry_capped(file, path, cap, budget, ImportError::MediaTooLarge)
}

fn read_entry_capped(
    file: &mut zip::read::ZipFile<'_, Cursor<&[u8]>>,
    path: &str,
    cap: u64,
    budget: &mut Budget,
    over_cap: fn(String) -> ImportError,
) -> Result<Vec<u8>, ImportError> {
    // Cheap early reject on the header; the `take` bound below is the guard.
    if file.size() > cap {
        return Err(over_cap(path.to_string()));
    }
    let compressed = file.compressed_size().max(1);
    let mut bytes = Vec::new();
    // Read at most `cap + 1` actual bytes, so a lying header cannot expand us.
    let mut limited = (&mut *file).take(cap + 1);
    limited
        .read_to_end(&mut bytes)
        .map_err(|e| ImportError::BadPackage(e.to_string()))?;
    let len = bytes.len() as u64;
    if len > cap {
        return Err(over_cap(path.to_string()));
    }
    if len > RATIO_FLOOR && len > MAX_RATIO.saturating_mul(compressed) {
        return Err(ImportError::SuspiciousRatio(path.to_string()));
    }
    budget.read = budget.read.saturating_add(len);
    if budget.read > MAX_UNCOMPRESSED {
        return Err(ImportError::ExpandsTooFar);
    }
    Ok(bytes)
}

fn entry_names(zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Vec<String>, ImportError> {
    (0..zip.len())
        .map(|index| {
            let file = zip
                .by_index(index)
                .map_err(|e| ImportError::BadPackage(e.to_string()))?;
            file.name()
                .map(|name| name.to_string())
                .map_err(|e| ImportError::BadPackage(e.to_string()))
        })
        .collect()
}

fn safe_zip_path(name: &str) -> bool {
    !name.starts_with('/')
        && !name.contains('\\')
        && !name.split('/').any(|p| p == ".." || p.is_empty())
}

fn safe_basename(name: &str) -> bool {
    !name.is_empty()
        && crate::office::store::valid_name(name)
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
}

fn numbered_part(name: &str, prefix: &str, suffix: &str) -> bool {
    name.starts_with(prefix)
        && name.ends_with(suffix)
        && safe_zip_path(name)
        && name[prefix.len()..name.len() - suffix.len()]
            .chars()
            .all(|c| c.is_ascii_digit())
}

fn slide_rels_path(slide: &str) -> String {
    let (dir, file) = slide.rsplit_once('/').unwrap_or(("", slide));
    format!("{dir}/_rels/{file}.rels")
}

fn mime_for(name: &str) -> String {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e)
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "emf" => "image/x-emf",
        "wmf" => "image/x-wmf",
        _ => "application/octet-stream",
    }
    .to_string()
}

fn relationships(xml: &str) -> BTreeMap<String, String> {
    tags_named(xml, "Relationship")
        .iter()
        .filter_map(|tag| {
            let id = attr(tag, "Id")?;
            let target = attr(tag, "Target")?;
            Some((id, target))
        })
        .collect()
}

fn resolve_relative(base: &str, target: &str) -> Option<String> {
    if target.contains('\\') {
        return None;
    }
    let mut parts: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        base.split('/').filter(|p| !p.is_empty()).collect()
    };
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p if p == ".." || p.contains('\\') => return None,
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

fn tags_named(xml: &str, local: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        if tag_local(tag) == local {
            out.push(tag.to_string());
        }
        rest = &rest[end + 1..];
    }
    out
}

fn tag_local(tag: &str) -> &str {
    let name = tag.strip_prefix('/').unwrap_or(tag);
    let name = name.split_whitespace().next().unwrap_or(name);
    let name = name.strip_suffix('/').unwrap_or(name);
    name.rsplit(':').next().unwrap_or(name)
}

fn attr(tag: &str, name: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(start) = tag.find(&needle) {
            let from = start + needle.len();
            let end = tag[from..].find(quote)? + from;
            return Some(unescape_xml(&tag[from..end]));
        }
    }
    None
}

fn unescape_xml(text: &str) -> String {
    text.replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn escape_html_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_attr(text: &str) -> String {
    escape_html_text(text)
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn render_html(
    name: &str,
    ext: &str,
    target: &str,
    selection: &mut Selection,
) -> Result<String, ImportError> {
    let mut html = String::with_capacity(64 * 1024);
    html.push_str("<section id=\"office\" data-name=\"");
    html.push_str(&escape_attr(name));
    html.push_str("\" data-ext=\"");
    html.push_str(&escape_attr(ext));
    html.push_str("\" data-target=\"");
    html.push_str(&escape_attr(target));
    html.push_str("\">");
    for part in &selection.parts {
        let body = embedded(&part.content);
        if part.main {
            html.push_str("<main data-losos-part=\"");
            html.push_str(&escape_attr(&part.path));
            html.push('"');
            if let Some(sheet) = &part.sheet {
                html.push_str(" data-losos-sheet=\"");
                html.push_str(&escape_attr(sheet));
                html.push('"');
            }
            if let Some(slide) = &part.slide {
                html.push_str(" data-losos-slide=\"");
                html.push_str(&escape_attr(slide));
                html.push('"');
            }
            html.push('>');
        } else {
            html.push_str("<template data-losos-part=\"");
            html.push_str(&escape_attr(&part.path));
            html.push_str("\">");
        }
        html.push_str(&body);
        html.push_str(if part.main { "</main>" } else { "</template>" });
    }
    let mut media = std::mem::take(&mut selection.media);
    media.sort_by(|a, b| a.path.cmp(&b.path));
    for file in media {
        html.push_str("<template data-losos-media=\"");
        html.push_str(&escape_attr(&file.path));
        html.push_str("\" data-losos-name=\"");
        html.push_str(&escape_attr(&file.name));
        html.push_str("\" data-mime=\"");
        html.push_str(&escape_attr(&file.mime));
        html.push_str("\">");
        html.push_str(&base64::engine::general_purpose::STANDARD.encode(file.bytes));
        html.push_str("</template>");
    }
    html.push_str("</section>");
    Ok(html)
}

/// XML declarations, doctypes and processing instructions are dropped; a
/// `prefix:` in an element name becomes `prefix-` so `DOMParser` keeps the
/// structure as an HTML custom element. Entities are left for it to decode.
pub fn normalize_xml(xml: &str) -> String {
    let bytes = xml.as_bytes();
    let mut out = String::with_capacity(xml.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            let ch = xml[i..].chars().next().unwrap_or('\u{FFFD}');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        if xml[i..].starts_with("<?") {
            i = skip_until(xml, i, "?>").unwrap_or(bytes.len());
            continue;
        }
        if xml[i..].starts_with("<!--") {
            i = skip_until(xml, i, "-->").unwrap_or(bytes.len());
            continue;
        }
        if xml[i..].starts_with("<!DOCTYPE") || xml[i..].starts_with("<!doctype") {
            i = skip_doctype(xml, i);
            continue;
        }
        if xml[i..].starts_with("<!") {
            i = skip_tag(xml, i).unwrap_or(bytes.len());
            continue;
        }
        let Some(end) = skip_tag(xml, i) else {
            out.push_str(&xml[i..]);
            break;
        };
        let tag = &xml[i + 1..end];
        let normalized = normalize_tag(tag);
        out.push('<');
        out.push_str(&normalized);
        out.push('>');
        i = end + 1;
    }
    out
}

fn skip_until(xml: &str, from: usize, needle: &str) -> Option<usize> {
    xml[from..].find(needle).map(|at| from + at + needle.len())
}

fn skip_doctype(xml: &str, from: usize) -> usize {
    let mut quote = None;
    let mut depth = 0usize;
    for (offset, ch) in xml[from..].char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            '>' if depth == 0 => return from + offset + 1,
            _ => {}
        }
    }
    xml.len()
}

fn skip_tag(xml: &str, from: usize) -> Option<usize> {
    let mut quote = None;
    for (offset, ch) in xml[from..].char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '>' => return Some(from + offset),
            _ => {}
        }
    }
    None
}

fn normalize_tag(tag: &str) -> String {
    let closing = tag.starts_with('/');
    let body = tag.strip_prefix('/').unwrap_or(tag);
    let self_closing = body.trim_end().ends_with('/');
    let body = body.trim_end().trim_end_matches('/');
    let (name, attrs) = match body.find(char::is_whitespace) {
        Some(at) => (&body[..at], &body[at..]),
        None => (body, ""),
    };
    let name = name.replace(':', "-");
    let attrs = attrs
        .replace("r:id=", "data-r-id=")
        .replace("r:embed=", "data-r-embed=");
    let mut out = String::new();
    if closing {
        out.push('/');
    }
    out.push_str(&name);
    out.push_str(&attrs);
    if self_closing && !closing {
        out.push_str("></");
        out.push_str(&name);
    }
    out
}

fn embedded(xml: &str) -> String {
    let normalized = normalize_xml(xml);
    let bytes = normalized.as_bytes();
    let mut out = String::with_capacity(normalized.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            let rest = &normalized[i + 2..];
            let closing = ["template", "section", "main"]
                .iter()
                .find(|tag| rest.len() >= tag.len() && rest[..tag.len()].eq_ignore_ascii_case(tag));
            if let Some(tag) = closing {
                out.push_str("&lt;/");
                out.push_str(tag);
                i += 2 + tag.len();
                continue;
            }
        }
        let ch = normalized[i..].chars().next().unwrap_or('\u{FFFD}');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::office::store::DirStore;
    use std::io::{Cursor, Write};

    fn package(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, bytes) in entries {
            zip.start_file(*name, opts).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn prepared(name: &str, entries: &[(&str, &[u8])]) -> String {
        prepare_office_import(name, &package(entries)).unwrap().html
    }

    #[test]
    fn normalization_turns_xml_namespaces_into_html_custom_elements() {
        let xml = concat!(
            "<?xml version=\"1.0\"?><!DOCTYPE w:document>",
            "<w:document xmlns:w=\"urn:example\"><w:p><w:r>",
            "<w:b/><w:t r:id=\"rId7\" r:embed=\"rId8\">Fish &amp; chips</w:t>",
            "</w:r></w:p></w:document>"
        );
        let html = normalize_xml(xml);
        assert!(html.contains("<w-document"), "{html}");
        assert!(html.contains("<w-p>"), "{html}");
        assert!(html.contains("<w-b></w-b>"), "{html}");
        assert!(html.contains("data-r-id=\"rId7\""), "{html}");
        assert!(html.contains("data-r-embed=\"rId8\""), "{html}");
        assert!(html.contains("Fish &amp; chips"), "{html}");
        assert!(!html.contains("<?xml"), "{html}");
        assert!(!html.contains("DOCTYPE"), "{html}");
        assert!(!html.contains("<w:b/>"), "{html}");
    }

    #[test]
    fn docx_parts_are_selected_before_notes_and_headers() {
        let html = prepared(
            "Trip.docx",
            &[
                (
                    "word/document.xml",
                    b"<w:document><w:t>Trip</w:t></w:document>",
                ),
                ("word/styles.xml", b"<w:styles/>"),
                ("word/numbering.xml", b"<w:numbering/>"),
                ("word/_rels/document.xml.rels", b"<Relationships/>"),
                ("word/footnotes.xml", b"<w:footnotes/>"),
                ("word/header2.xml", b"<w:hdr>Header</w:hdr>"),
                ("word/media/tent.png", b"\x89PNG"),
            ],
        );
        let order = [
            "data-losos-part=\"word/styles.xml\"",
            "data-losos-part=\"word/numbering.xml\"",
            "data-losos-part=\"word/_rels/document.xml.rels\"",
            "data-losos-part=\"word/document.xml\"",
            "data-losos-part=\"word/footnotes.xml\"",
            "data-losos-part=\"word/header2.xml\"",
            "data-losos-media=\"word/media/tent.png\"",
        ];
        let mut last = 0;
        for part in order {
            let at = html
                .find(part)
                .unwrap_or_else(|| panic!("missing {part}: {html}"));
            assert!(at > last, "{part} came too early: {html}");
            last = at;
        }
        assert!(html.contains("<w-t>Trip</w-t>"), "{html}");
        assert!(html.contains("data-mime=\"image/png\""), "{html}");
    }

    #[test]
    fn xlsx_sheets_follow_workbook_order_and_keep_shared_strings() {
        let workbook = concat!(
            "<workbook><sheets>",
            "<sheet name=\"Budget\" sheetId=\"1\" r:id=\"rId7\"/>",
            "<sheet name=\"Trip\" sheetId=\"2\" r:id=\"rId3\"/>",
            "</sheets></workbook>"
        );
        let rels = concat!(
            "<Relationships>",
            "<Relationship Id=\"rId7\" Target=\"worksheets/sheet2.xml\"/>",
            "<Relationship Id=\"rId3\" Target=\"worksheets/sheet1.xml\"/>",
            "</Relationships>"
        );
        let html = prepared(
            "Trip.xlsx",
            &[
                ("xl/workbook.xml", workbook.as_bytes()),
                ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
                ("xl/sharedStrings.xml", b"<sst><si><t>Tent</t></si></sst>"),
                ("xl/styles.xml", b"<styleSheet/>"),
                (
                    "xl/worksheets/sheet1.xml",
                    b"<worksheet><c r=\"A1\">1</c></worksheet>",
                ),
                (
                    "xl/worksheets/sheet2.xml",
                    b"<worksheet><c r=\"A1\">2</c></worksheet>",
                ),
            ],
        );
        let budget = html.find("data-losos-sheet=\"Budget\"").unwrap();
        let trip = html.find("data-losos-sheet=\"Trip\"").unwrap();
        assert!(budget < trip, "{html}");
        assert!(
            html.contains("data-losos-part=\"xl/sharedStrings.xml\""),
            "{html}"
        );
        assert!(
            html.contains("data-losos-part=\"xl/worksheets/sheet2.xml\""),
            "{html}"
        );
    }

    #[test]
    fn pptx_slides_follow_presentation_order_not_filename_order() {
        let presentation = concat!(
            "<p:presentation><p:sldIdLst>",
            "<p:sldId id=\"256\" r:id=\"rId9\"/>",
            "<p:sldId id=\"257\" r:id=\"rId2\"/>",
            "<p:sldId id=\"258\" r:id=\"rId5\"/>",
            "</p:sldIdLst></p:presentation>"
        );
        let rels = concat!(
            "<Relationships>",
            "<Relationship Id=\"rId9\" Target=\"slides/slide3.xml\"/>",
            "<Relationship Id=\"rId2\" Target=\"slides/slide1.xml\"/>",
            "<Relationship Id=\"rId5\" Target=\"slides/slide2.xml\"/>",
            "</Relationships>"
        );
        let html = prepared(
            "Trip.pptx",
            &[
                ("ppt/presentation.xml", presentation.as_bytes()),
                ("ppt/_rels/presentation.xml.rels", rels.as_bytes()),
                ("ppt/slides/slide1.xml", b"<p:sld><a:t>One</a:t></p:sld>"),
                ("ppt/slides/slide2.xml", b"<p:sld><a:t>Two</a:t></p:sld>"),
                ("ppt/slides/slide3.xml", b"<p:sld><a:t>Three</a:t></p:sld>"),
                (
                    "ppt/notesSlides/notesSlide1.xml",
                    b"<p:notes><a:t>Note</a:t></p:notes>",
                ),
                ("ppt/slideLayouts/slideLayout1.xml", b"<p:sldLayout/>"),
                ("ppt/media/hero.jpg", b"jpeg"),
            ],
        );
        let parts = [
            "data-losos-part=\"ppt/slides/slide3.xml\"",
            "data-losos-part=\"ppt/slides/slide1.xml\"",
            "data-losos-part=\"ppt/slides/slide2.xml\"",
        ];
        let mut last = 0;
        for part in parts {
            let at = html
                .find(part)
                .unwrap_or_else(|| panic!("missing {part}: {html}"));
            assert!(at > last, "{part} came too early: {html}");
            last = at;
        }
        assert!(
            html.contains("data-losos-part=\"ppt/notesSlides/notesSlide1.xml\""),
            "{html}"
        );
        assert!(
            html.contains("data-losos-media=\"ppt/media/hero.jpg\""),
            "{html}"
        );
    }

    #[test]
    fn odf_parts_and_pictures_are_selected() {
        let html = prepared(
            "Trip.odt",
            &[
                (
                    "content.xml",
                    b"<office:text><text:p>Trip</text:p></office:text>",
                ),
                ("styles.xml", b"<office:styles/>"),
                ("meta.xml", b"<office:meta/>"),
                ("META-INF/manifest.xml", b"<manifest:manifest/>"),
                ("Pictures/tent.png", b"\x89PNG"),
            ],
        );
        assert!(html.contains("data-losos-part=\"content.xml\""), "{html}");
        assert!(html.contains("data-losos-part=\"styles.xml\""), "{html}");
        assert!(
            html.contains("data-losos-media=\"Pictures/tent.png\""),
            "{html}"
        );
    }

    #[test]
    fn packages_over_the_compressed_limit_are_rejected() {
        // The size check runs before the ZIP is opened, so the bytes need not
        // be a package. Deflate compresses a run of one byte to a few KiB,
        // which is what made this fixture pass the limit it means to cross.
        let bytes = vec![b'x'; MAX_PACKAGE + 1];
        assert!(matches!(
            prepare_office_import("Huge.docx", &bytes),
            Err(ImportError::PackageTooLarge)
        ));
    }

    /// Pseudo-random bytes a simple xorshift produces, so deflate cannot shrink
    /// them and a large honest picture stays large on disk.
    fn xorshift_bytes(len: usize) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            out.extend_from_slice(&state.to_le_bytes());
        }
        out.truncate(len);
        out
    }

    /// A minimal one-slide pptx: presentation, relationships and one slide.
    fn one_slide_deck() -> Vec<(String, Vec<u8>)> {
        vec![
            (
                "ppt/presentation.xml".to_string(),
                b"<p:presentation><p:sldIdLst><p:sldId r:id=\"rId1\"/></p:sldIdLst></p:presentation>"
                    .to_vec(),
            ),
            (
                "ppt/_rels/presentation.xml.rels".to_string(),
                b"<Relationship Id=\"rId1\" Target=\"slides/slide1.xml\"/>".to_vec(),
            ),
            ("ppt/slides/slide1.xml".to_string(), b"<p:sld/>".to_vec()),
        ]
    }

    #[test]
    fn a_large_but_honest_deck_is_accepted() {
        let media_len = 4 * 1024 * 1024;
        let mut entries: Vec<(String, Vec<u8>)> = one_slide_deck();
        for n in 1..=3 {
            entries.push((format!("ppt/media/image{n}.png"), xorshift_bytes(media_len)));
        }
        let borrowed: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let package = package(&borrowed);
        // Uncompressed total is well past the old 8 MiB limit.
        assert!(entries.iter().map(|(_, b)| b.len()).sum::<usize>() > 8 * 1024 * 1024);
        let prepared = prepare_office_import("Deck.pptx", &package).unwrap();
        assert_eq!(prepared.target, "slides");
        assert!(
            prepared
                .html
                .contains("data-losos-media=\"ppt/media/image3.png\""),
            "{}",
            prepared.html
        );
    }

    #[test]
    fn a_zip_bomb_part_is_refused() {
        let mut slide = b"<p:sld>".to_vec();
        slide.extend(std::iter::repeat_n(b' ', 20 * 1024 * 1024));
        slide.extend_from_slice(b"</p:sld>");
        let mut entries = one_slide_deck();
        // Replace the slide with a highly compressible 20 MiB part.
        entries.retain(|(name, _)| name != "ppt/slides/slide1.xml");
        entries.push(("ppt/slides/slide1.xml".to_string(), slide));
        let borrowed: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        assert!(matches!(
            prepare_office_import("Bomb.pptx", &package(&borrowed)),
            Err(ImportError::PartTooLarge(_)) | Err(ImportError::SuspiciousRatio(_))
        ));
    }

    #[test]
    fn a_compressible_media_bomb_is_refused() {
        let mut entries = one_slide_deck();
        entries.push(("ppt/media/a.png".to_string(), vec![0u8; 8 * 1024 * 1024]));
        let borrowed: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        assert!(matches!(
            prepare_office_import("Bomb.pptx", &package(&borrowed)),
            Err(ImportError::SuspiciousRatio(_))
        ));
    }

    #[test]
    fn too_many_entries_are_refused() {
        let names: Vec<String> = (0..=MAX_ENTRIES).map(|i| format!("entry{i}.txt")).collect();
        let borrowed: Vec<(&str, &[u8])> = names
            .iter()
            .map(|name| (name.as_str(), b"x".as_slice()))
            .collect();
        assert!(matches!(
            prepare_office_import("Many.docx", &package(&borrowed)),
            Err(ImportError::TooManyEntries)
        ));
    }

    #[test]
    fn traversal_media_names_are_not_selected() {
        let html = prepared(
            "Trip.docx",
            &[
                ("word/document.xml", b"<w:document/>"),
                ("word/media/../evil.png", b"evil"),
                ("word/media/safe.png", b"safe"),
            ],
        );
        assert!(!html.contains("evil.png"), "{html}");
        assert!(html.contains("word/media/safe.png"), "{html}");
    }

    fn source_store() -> (tempfile::TempDir, DirStore, String) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("Trips")).unwrap();
        std::fs::write(dir.path().join("Trips/Trip.docx"), b"source").unwrap();
        let id = DirStore::id_for("Trips/Trip.docx");
        let store = DirStore::new(dir.path());
        (dir, store, id)
    }

    #[test]
    fn an_import_packs_its_pictures_and_leaves_no_sibling_files() {
        if std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("Trips")).unwrap();
        std::fs::write(dir.path().join("Trips/Trip.pptx"), b"source").unwrap();
        let store = DirStore::new(dir.path());
        let id = DirStore::id_for("Trips/Trip.pptx");
        let media = BTreeMap::from([("image1.png".to_string(), "aGVsbG8=".to_string())]);
        let body = "# Trip\n\n<img src=\"image1.png\"/>\n";
        // Two imports with the same picture name both succeed.
        let first = create_imported(&store, "u", &id, "Trip.pptx", body, &media).unwrap();
        let second = create_imported(&store, "u", &id, "Trip.pptx", body, &media).unwrap();
        assert!(first.1.ends_with(".slidesx"), "{}", first.1);
        assert!(second.1.ends_with(".slidesx"), "{}", second.1);
        // The folder holds only the source and two `.slidesx` files; no
        // sibling `image1.png`.
        let mut names: Vec<String> = std::fs::read_dir(dir.path().join("Trips"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names.len(), 3, "{names:?}");
        assert!(names.contains(&"Trip.pptx".to_string()), "{names:?}");
        assert_eq!(
            names.iter().filter(|n| n.ends_with(".slidesx")).count(),
            2,
            "{names:?}"
        );
        assert!(!names.iter().any(|n| n == "image1.png"), "{names:?}");
        // Unpacking the second shows media `image1.png` and the document
        // unchanged.
        let packed = store.read("u", &second.0).unwrap();
        let package = crate::office::archive::unpack(&packed).unwrap();
        assert_eq!(
            package.media,
            vec![("image1.png".to_string(), b"hello".to_vec())],
            "{package:?}"
        );
        assert_eq!(package.document, body);
    }

    #[test]
    fn create_refuses_untrusted_media_without_a_native_file() {
        let (dir, store, id) = source_store();
        let media = BTreeMap::from([("../evil.png".to_string(), "aGVsbG8=".to_string())]);
        assert!(matches!(
            create_imported(&store, "u", &id, "Trip.docx", "# Trip\n", &media),
            Err(CreateError::Import(ImportError::InvalidMediaName(_)))
        ));
        assert!(!dir.path().join("Trips/Trip.paperx").exists());
    }

    #[test]
    fn validate_body_refuses_empty_raw_and_lossy_documents() {
        assert!(validate_body("# Trip\n").is_ok());
        assert!(matches!(validate_body(" \n"), Err(ImportError::EmptyBody)));
        assert!(matches!(
            validate_body("<w-t>Trip</w-t>"),
            Err(ImportError::RawMarkup)
        ));
        assert!(matches!(
            validate_body("Imported from Trip.docx. Formatting was not preserved."),
            Err(ImportError::LossyNotice)
        ));
        assert!(matches!(
            validate_body(&"x".repeat(MAX_MDX + 1)),
            Err(ImportError::BodyTooLarge)
        ));
    }

    #[test]
    fn a_real_powerpoint_deck_is_prepared_with_every_slide_and_picture() {
        let bytes = include_bytes!("fixtures/deck.pptx");
        let prepared = prepare_office_import("Udalosti zo zivota itakov IV_OST.pptx", bytes)
            .expect("a real python-pptx deck must prepare");
        assert_eq!(prepared.target, "slides");
        let html = &prepared.html;
        let mut last = 0usize;
        for n in 1..=4 {
            let needle = format!("data-losos-slide=\"{n}\"");
            let at = html
                .find(&needle)
                .unwrap_or_else(|| panic!("missing {needle}: {html}"));
            assert!(at > last, "{needle} came too early: {html}");
            last = at;
        }
        for media in [
            "data-losos-media=\"ppt/media/image1.png\"",
            "data-losos-media=\"ppt/media/image2.png\"",
            "data-losos-media=\"ppt/media/image3.png\"",
        ] {
            assert!(html.contains(media), "missing {media}: {html}");
        }
        assert!(
            html.contains("data-losos-part=\"ppt/notesSlides/notesSlide1.xml\""),
            "{html}"
        );
    }
}
