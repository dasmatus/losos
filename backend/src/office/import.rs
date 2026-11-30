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

/// A source package larger than this is refused before it is opened.
pub const MAX_PACKAGE: usize = 8 * 1024 * 1024;
/// The consolidated document sent to the browser is bounded as well.
pub const MAX_HTML: usize = 8 * 1024 * 1024;
/// One media file inside that document.
pub const MAX_MEDIA: usize = 4 * 1024 * 1024;
/// The same limit `losos-mdx` applies to a source before it is parsed.
pub const MAX_MDX: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    #[error("office file .{0} is not a supported import format")]
    Unsupported(String),
    #[error("office package is over the 8 MiB limit")]
    PackageTooLarge,
    #[error("consolidated HTML is over the 8 MiB limit")]
    HtmlTooLarge,
    #[error("media file {0} is over the 4 MiB limit")]
    MediaTooLarge(String),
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

/// Write the media, then create the native document. Media use their exact
/// names: an import must not silently overwrite a file that is already there.
/// Returns the new file id and name, or an error; no `.paper`/`.slides` is
/// created unless every media file was written first.
pub fn create_imported(
    store: &dyn OfficeStore,
    user: &str,
    file_id: &str,
    source_name: &str,
    body: &str,
    media: &BTreeMap<String, String>,
) -> Result<(String, String), CreateError> {
    validate_body(body)?;
    let files = decode_media(media)?;
    for (name, bytes) in files {
        store.create(user, file_id, &name, &bytes, CreateMode::Exact)?;
    }
    let ext = crate::office::extension(source_name).unwrap_or_default();
    let target = Capabilities::native()
        .action(&ext)
        .and_then(|a| a.import_target)
        .unwrap_or("paper");
    let (id, info) = store.create(
        user,
        file_id,
        &native_name(source_name, target),
        body.as_bytes(),
        CreateMode::Unique,
    )?;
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

/// The native name a converted document gets. A taken name is numbered by
/// the store's `CreateMode::Unique`.
pub fn native_name(name: &str, target: &str) -> String {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let ext = if target == "slides" {
        "slides"
    } else {
        "paper"
    };
    format!("{stem}.{ext}")
}

/// Decode and validate the media map the browser sends with a converted body.
pub fn decode_media(
    media: &BTreeMap<String, String>,
) -> Result<Vec<(String, Vec<u8>)>, ImportError> {
    let mut out = Vec::with_capacity(media.len());
    for (name, encoded) in media {
        if !safe_basename(name) {
            return Err(ImportError::InvalidMediaName(name.clone()));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded.as_bytes())
            .map_err(|_| ImportError::InvalidMedia(name.clone()))?;
        if bytes.len() > MAX_MEDIA {
            return Err(ImportError::MediaTooLarge(name.clone()));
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
    match ext {
        "docx" | "docm" | "dotx" => select_docx(&mut zip),
        "xlsx" | "xlsm" | "xlsb" => select_xlsx(&mut zip),
        "pptx" | "pptm" | "ppsx" => select_pptx(&mut zip),
        _ => select_odf(&mut zip),
    }
}

fn select_docx(zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    for path in [
        "word/styles.xml",
        "word/numbering.xml",
        "word/_rels/document.xml.rels",
    ] {
        add_template(zip, &mut out, path)?;
    }
    add_main(zip, &mut out, "word/document.xml")?;
    for path in [
        "word/footnotes.xml",
        "word/endnotes.xml",
        "word/comments.xml",
        "word/commentsExtended.xml",
    ] {
        add_template(zip, &mut out, path)?;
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
        add_template(zip, &mut out, &path)?;
    }
    add_media(zip, &mut out, "word/media/", &names)?;
    Ok(out)
}

fn select_xlsx(zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    add_template(zip, &mut out, "xl/workbook.xml")?;
    add_template(zip, &mut out, "xl/_rels/workbook.xml.rels")?;
    add_template(zip, &mut out, "xl/sharedStrings.xml")?;
    add_template(zip, &mut out, "xl/styles.xml")?;

    let workbook = read_required(zip, "xl/workbook.xml")?;
    let rels = read_text(zip, "xl/_rels/workbook.xml.rels")?.unwrap_or_default();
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
            read_text(zip, &path)?.ok_or_else(|| ImportError::MissingPart(path.clone()))?;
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
        add_template(zip, &mut out, &path)?;
    }
    add_media(zip, &mut out, "xl/media/", &names)?;
    Ok(out)
}

fn select_pptx(zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    add_template(zip, &mut out, "ppt/presentation.xml")?;
    add_template(zip, &mut out, "ppt/_rels/presentation.xml.rels")?;

    let presentation = read_required(zip, "ppt/presentation.xml")?;
    let rels = read_text(zip, "ppt/_rels/presentation.xml.rels")?.unwrap_or_default();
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
        add_template(zip, &mut out, &rels_path)?;
    }
    for (index, path) in slides.iter().enumerate() {
        let content =
            read_text(zip, path)?.ok_or_else(|| ImportError::MissingPart(path.clone()))?;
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
            add_template(zip, &mut out, &path)?;
        }
    }
    add_media(zip, &mut out, "ppt/media/", &names)?;
    Ok(out)
}

fn select_odf(zip: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Selection, ImportError> {
    let mut out = Selection::default();
    for path in ["styles.xml", "meta.xml", "META-INF/manifest.xml"] {
        add_template(zip, &mut out, path)?;
    }
    add_main(zip, &mut out, "content.xml")?;
    let names = entry_names(zip)?;
    add_media(zip, &mut out, "Pictures/", &names)?;
    Ok(out)
}

fn add_template(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    path: &str,
) -> Result<(), ImportError> {
    if let Some(content) = read_text(zip, path)? {
        out.parts.push(Part::template(path, content));
    }
    Ok(())
}

fn add_main(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    path: &str,
) -> Result<(), ImportError> {
    let content = read_required(zip, path)?;
    out.parts.push(Part::main(path, content));
    Ok(())
}

fn add_media(
    zip: &mut ZipArchive<Cursor<&[u8]>>,
    out: &mut Selection,
    prefix: &str,
    names: &[String],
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
        if file.size() > MAX_MEDIA as u64 {
            return Err(ImportError::MediaTooLarge(path.clone()));
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)
            .map_err(|e| ImportError::BadPackage(e.to_string()))?;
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
) -> Result<Option<String>, ImportError> {
    let mut file = match zip.by_name(path) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(ImportError::BadPackage(e.to_string())),
    };
    let mut text = String::new();
    file.read_to_string(&mut text)
        .map_err(|_| ImportError::BadPart(path.to_string()))?;
    Ok(Some(text))
}

fn read_required(zip: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<String, ImportError> {
    read_text(zip, path)?.ok_or_else(|| ImportError::MissingPart(path.to_string()))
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
    fn packages_over_eight_mib_are_rejected() {
        // The size check runs before the ZIP is opened, so the bytes need not
        // be a package. Deflate compresses a run of one byte to a few KiB,
        // which is what made this fixture pass the limit it means to cross.
        let bytes = vec![b'x'; MAX_PACKAGE + 1];
        assert!(matches!(
            prepare_office_import("Huge.docx", &bytes),
            Err(ImportError::PackageTooLarge)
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
    fn create_writes_media_beside_the_source_then_the_native_file() {
        let (dir, store, id) = source_store();
        let media = BTreeMap::from([("tent.png".to_string(), "aGVsbG8=".to_string())]);
        let (new_id, name) =
            create_imported(&store, "u", &id, "Trip.docx", "# Trip plan\n", &media).unwrap();
        assert_eq!(name, "Trip.paper");
        assert_eq!(new_id, DirStore::id_for("Trips/Trip.paper"));
        assert_eq!(
            std::fs::read(dir.path().join("Trips/tent.png")).unwrap(),
            b"hello"
        );
        assert_eq!(store.read("u", &new_id).unwrap(), b"# Trip plan\n");
    }

    #[test]
    fn create_refuses_untrusted_media_without_a_native_file() {
        let (dir, store, id) = source_store();
        let media = BTreeMap::from([("../evil.png".to_string(), "aGVsbG8=".to_string())]);
        assert!(matches!(
            create_imported(&store, "u", &id, "Trip.docx", "# Trip\n", &media),
            Err(CreateError::Import(ImportError::InvalidMediaName(_)))
        ));
        assert!(!dir.path().join("Trips/Trip.paper").exists());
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
}
