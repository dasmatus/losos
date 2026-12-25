//! The native `.sheets` file: a tar.xz with exactly three regular members —
//! `manifest.json`, `workbook.db` (the database, in SQLite's format) and
//! `document.mdx` (the MDX cells). A hostile archive is refused before any
//! of it is written: fixed member names, no absolute or parent paths, no
//! links or directories, caps on input, output, entry count and entry size,
//! and a SQLite header check. MDX is only ever rendered through losos-mdx's
//! allowlist, never executed.

use crate::sheets::store::{self, Store};
use losos_mdx::{Flavour, Limit, Plain};
use losos_workbook_core::archive::document::{MdxCell, MdxDocument};
use losos_workbook_core::archive::limits::ArchiveLimit;
use losos_workbook_core::archive::manifest::Manifest;
use losos_workbook_core::archive::members::Members;
use serde_json::Value;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Renders an MDX cell with the box's sanitizer, so no script, handler or `javascript:` URL
/// survives; the page may render the same source in wasm, and neither path executes it.
/// # Errors
/// When the work it names fails; the error says why.
pub fn render_mdx(source: &str) -> Result<Value, String> {
    let max = Limit::Source.get();
    if source.len() > max {
        return Err(format!("MDX is over the {max} byte limit"));
    }
    let rendered = Flavour::Mdx
        .render(source, &Plain)
        .map_err(|e| e.to_string())?;
    serde_json::to_value(rendered).map_err(|e| e.to_string())
}

pub(crate) fn xz_compress(data: &[u8], max_in: usize, max_out: u64) -> Result<Vec<u8>, String> {
    if data.len() > max_in {
        return Err("workbook is too large to export".to_string());
    }
    let mut file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
    file.write_all(data).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    let out = Command::new("xz")
        .arg("--compress")
        .arg("--stdout")
        .arg("--threads=1")
        .arg(file.path())
        .output()
        .map_err(|e| format!("xz is unavailable: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "xz failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    if out.stdout.len() as u64 > max_out {
        return Err("compressed workbook is too large".to_string());
    }
    Ok(out.stdout)
}

pub(crate) fn xz_decompress_bytes(data: &[u8], cap: usize) -> Result<Vec<u8>, String> {
    let mut file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
    file.write_all(data).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    xz_decompress(file.path(), cap)
}

pub(crate) fn xz_decompress(path: &Path, cap: usize) -> Result<Vec<u8>, String> {
    let mut child = Command::new("xz")
        .arg("--decompress")
        .arg("--stdout")
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("xz is unavailable: {e}"))?;
    let mut out = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "xz has no output".to_string())?;
    loop {
        let n = stdout.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        if out.len() + n > cap {
            let _ = child.kill();
            let _ = child.wait();
            return Err("archive expands past the size cap".to_string());
        }
        out.extend_from_slice(&buf[..n]);
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("xz could not read the archive".to_string());
    }
    Ok(out)
}

fn tar_member(name: &str, data: &[u8], builder: &mut tar::Builder<Vec<u8>>) -> Result<(), String> {
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o600);
    header.set_mtime(0);
    header.set_uid(0);
    header.set_gid(0);
    header.set_cksum();
    builder
        .append_data(&mut header, name, data)
        .map_err(|e| e.to_string())
}

/// Writes a workbook to `<name>.sheets`, with every MDX cell tagged by sheet,
/// column and row, so a round trip keeps the database and the rich text.
/// # Errors
/// When the work it names fails; the error says why.
pub fn export_workbook(root: &Path, id: &str, out: &Path) -> Result<(), String> {
    let store = Store::open(root, id)?;
    let name = store.name()?;
    let sheets = store.list_sheets()?;
    let mut document = MdxDocument::new();
    for sheet in &sheets {
        for (col, row, source) in store.mdx_cells(&sheet.id)? {
            document.add(&sheet.id, &col, row, &source)?;
        }
    }
    let manifest = Manifest::new(name, sheets.iter().map(|s| s.id.clone()).collect()).to_bytes()?;
    let db = store.to_bytes()?;
    let mut builder = tar::Builder::new(Vec::new());
    tar_member("manifest.json", &manifest, &mut builder)?;
    tar_member("workbook.db", &db, &mut builder)?;
    tar_member("document.mdx", document.text().as_bytes(), &mut builder)?;
    let tar = builder.into_inner().map_err(|e| e.to_string())?;
    let xz = xz_compress(
        &tar,
        ArchiveLimit::Extract as usize,
        ArchiveLimit::Input as u64,
    )?;
    fs::write(out, xz).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Reads a `.sheets` file into a new workbook, executing nothing: the database
/// is copied after a header check, the MDX checked by the sanitizer first.
/// # Errors
/// When the work it names fails; the error says why.
pub fn import_sheets(path: &Path, root: &Path) -> Result<store::Workbook, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > ArchiveLimit::Input as u64 {
        return Err("not a regular .sheets file, or it is too large".to_string());
    }
    let bytes = xz_decompress(path, ArchiveLimit::Extract as usize)?;
    let mut archive = tar::Archive::new(Cursor::new(bytes));
    let mut members = Members::default();
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        members.enter()?;
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned();
        let size = entry.size();
        Members::check(&name, entry.header().entry_type().is_file(), size)?;
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
        members.keep(name, size, data)?;
    }
    Manifest::read(members.get("manifest.json")?)?;
    let db = members.get("workbook.db")?;
    let document = members.get("document.mdx")?;
    let document = std::str::from_utf8(document).map_err(|e| e.to_string())?;
    if document.len() > Limit::Source.get() * 4 {
        return Err("MDX document is too large".to_string());
    }
    // Validate every cell through the sanitizer before writing anything.
    for (_, _, _, source) in parse_mdx_document(document)? {
        let rendered = render_mdx(&source)?;
        let html = rendered.get("html").and_then(Value::as_str);
        MdxDocument::check_rendered(html.unwrap_or_default())?;
    }
    let id = store::new_id();
    let file = store::WorkbookFile::of(root, &id)?.install(db)?;
    let filled = Store::open(root, &id).and_then(|mut store| {
        store.apply_mdx_document(document)?;
        store.name()
    });
    let name = filled.inspect_err(|_| file.forget())?;
    Ok(store::Workbook { id, name })
}

/// Splits the generated MDX document into `(sheet, column, row, source)`,
/// each sheet's id checked.
pub(crate) fn parse_mdx_document(source: &str) -> Result<Vec<MdxCell>, String> {
    MdxDocument::cells(source, |id| store::id_ok(id).is_ok())
}
