//! The native `.sheets` file: a tar.xz with exactly three regular members —
//! `manifest.json`, `workbook.db` (the SQLite/libSQL database) and
//! `document.mdx` (the MDX cells). A hostile archive is refused before any
//! of it is written: fixed member names, no absolute or parent paths, no
//! links or directories, caps on input, output, entry count and entry size,
//! and a SQLite header check. MDX is only ever rendered through losos-mdx's
//! allowlist, never executed.

use crate::sheets::store::{self, Store};
use losos_mdx::{render, Flavour, Plain};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

/// A workbook file is at most 32 MiB compressed.
pub const MAX_INPUT: u64 = 32 * 1024 * 1024;
/// No archive may expand past 256 MiB, whatever its header claims.
pub const MAX_EXTRACT: usize = 256 * 1024 * 1024;
/// Three members now; a few extra are harmless, but not an unbounded tree.
pub const MAX_ENTRIES: usize = 16;
pub const MAX_ENTRY: u64 = 64 * 1024 * 1024;

const MEMBERS: [&str; 3] = ["manifest.json", "workbook.db", "document.mdx"];

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    name: String,
    sheets: Vec<String>,
}

/// Renders an MDX cell with the box's own parser and sanitizer. The HTML is
/// an allowlist result: no script, event handler or `javascript:` URL can
/// survive it. The page may render the same source in wasm; neither path
/// executes it.
pub fn render_mdx(source: &str) -> Result<Value, String> {
    if source.len() > losos_mdx::MAX_SOURCE {
        return Err(format!(
            "MDX is over the {} byte limit",
            losos_mdx::MAX_SOURCE
        ));
    }
    let rendered = render(source, Flavour::Mdx, &Plain).map_err(|e| e.to_string())?;
    serde_json::to_value(rendered).map_err(|e| e.to_string())
}

/// Rejects archive paths that try to leave the target directory or name
/// anything outside the three members. Checked even though the allowlist
/// alone would catch them: the two rules should not depend on each other.
fn safe_member(name: &str) -> Result<&str, String> {
    // tar writers may prefix a plain member with "./"; that is the same
    // file, but an absolute path or a parent component never is.
    let name = name.strip_prefix("./").unwrap_or(name);
    let path = Path::new(name);
    if path.is_absolute()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.contains('\0')
        || path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(format!("unsafe archive member {name:?}"));
    }
    MEMBERS
        .iter()
        .find(|m| **m == name)
        .copied()
        .ok_or_else(|| format!("unexpected archive member {name:?}"))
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
    let mut buf = [0u8; 64 * 1024];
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

/// Writes a workbook to `<name>.sheets`. The MDX document holds every MDX
/// cell, tagged by sheet, column and row, so an export/import round trip
/// keeps both the database and the rich text.
pub fn export_workbook(root: &Path, id: &str, out: &Path) -> Result<(), String> {
    let store = Store::open(root, id)?;
    let name = store.name()?;
    let sheets = store.list_sheets()?;
    let mut document = String::from(
        "<!-- LosOS Sheets MDX cells. Generated: coordinates are sheet/column/row. -->\n",
    );
    for sheet in &sheets {
        for (col, row, source) in store.mdx_cells(&sheet.id)? {
            document.push_str(&format!("\n## {}/{}/{}\n\n~~~~mdx\n", sheet.id, col, row));
            // The source itself can contain the closing fence with fewer
            // tildes; four in a row is reserved by the exporter.
            if source.contains("\n~~~~") {
                return Err("an MDX cell contains the document fence".to_string());
            }
            document.push_str(&source);
            document.push_str("\n~~~~\n");
        }
    }
    let manifest = Manifest {
        format: "losos-sheets".to_string(),
        version: 1,
        name,
        sheets: sheets.iter().map(|s| s.id.clone()).collect(),
    };
    let manifest = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let db = store.into_bytes()?;
    let mut builder = tar::Builder::new(Vec::new());
    tar_member("manifest.json", &manifest, &mut builder)?;
    tar_member("workbook.db", &db, &mut builder)?;
    tar_member("document.mdx", document.as_bytes(), &mut builder)?;
    let tar = builder.into_inner().map_err(|e| e.to_string())?;
    let xz = xz_compress(&tar, MAX_EXTRACT, MAX_INPUT)?;
    fs::write(out, xz).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Reads a `.sheets` file into a new workbook. Nothing from the archive is
/// executed: the database file is copied after a header check, the MDX is
/// rendered through the sanitizer to validate it, and only then written.
pub fn import_sheets(path: &Path, root: &Path) -> Result<store::Workbook, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > MAX_INPUT {
        return Err("not a regular .sheets file, or it is too large".to_string());
    }
    let bytes = xz_decompress(path, MAX_EXTRACT)?;
    let mut archive = tar::Archive::new(Cursor::new(bytes));
    let mut members = BTreeMap::new();
    let mut count = 0usize;
    for entry in archive.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        count += 1;
        if count > MAX_ENTRIES {
            return Err("too many archive entries".to_string());
        }
        let name = entry
            .path()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .into_owned();
        safe_member(&name)?;
        if !entry.header().entry_type().is_file() {
            return Err(format!("archive member {name} is not a regular file"));
        }
        if entry.size() > MAX_ENTRY {
            return Err(format!("archive member {name} is too large"));
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
        if data.len() as u64 != entry.size() {
            return Err(format!("archive member {name} changed length"));
        }
        members.insert(name, data);
    }
    let manifest_bytes = members
        .get("manifest.json")
        .ok_or_else(|| "no manifest.json in the archive".to_string())?;
    let manifest: Manifest =
        serde_json::from_slice(manifest_bytes).map_err(|e| format!("bad manifest: {e}"))?;
    if manifest.format != "losos-sheets" || manifest.version != 1 {
        return Err("unsupported .sheets format".to_string());
    }
    let db = members
        .get("workbook.db")
        .ok_or_else(|| "no workbook.db in the archive".to_string())?;
    let document = members
        .get("document.mdx")
        .ok_or_else(|| "no document.mdx in the archive".to_string())?;
    let document = std::str::from_utf8(document).map_err(|e| e.to_string())?;
    if document.len() > losos_mdx::MAX_SOURCE * 4 {
        return Err("MDX document is too large".to_string());
    }
    // Validate every cell through the sanitizer before writing anything.
    for (_, _, _, source) in parse_mdx_document(document)? {
        let html = render_mdx(&source)?
            .get("html")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_ascii_lowercase();
        for marker in ["<script", "onerror=", "onload=", "javascript:", "<iframe"] {
            if html.contains(marker) {
                return Err("MDX cell did not pass sanitization".to_string());
            }
        }
    }
    let id = store::new_id();
    store::install_database(root, &id, db)?;
    let mut store = Store::open(root, &id)?;
    store.apply_mdx_document(document)?;
    Ok(store::Workbook {
        id,
        name: store.name()?,
    })
}

/// Splits the generated MDX document into `(sheet, column, row, source)`.
/// Only the generated shape is accepted; arbitrary headings are ignored so a
/// hand-edited document cannot invent fields.
pub fn parse_mdx_document(source: &str) -> Result<Vec<(String, String, u64, String)>, String> {
    let mut out = Vec::new();
    let mut current: Option<(String, String, u64)> = None;
    let mut body: Option<String> = None;
    for line in source.lines() {
        if let Some(coords) = line.strip_prefix("## ") {
            let parts = coords.split('/').collect::<Vec<_>>();
            if parts.len() != 3
                || store::id_ok(parts[0]).is_err()
                || !parts[1].starts_with('c')
                || !parts[1][1..].chars().all(|c| c.is_ascii_digit())
            {
                return Err(format!("bad MDX cell coordinates {coords:?}"));
            }
            let row = parts[2]
                .parse::<u64>()
                .map_err(|_| "bad MDX row".to_string())?;
            current = Some((parts[0].to_string(), parts[1].to_string(), row));
            continue;
        }
        if line == "~~~~mdx" {
            if current.is_none() || body.is_some() {
                return Err("unexpected MDX fence".to_string());
            }
            body = Some(String::new());
            continue;
        }
        if line == "~~~~" {
            let (coords, text) = (current.take(), body.take());
            match (coords, text) {
                (Some((sheet, col, row)), Some(text)) => out.push((sheet, col, row, text)),
                _ => return Err("unbalanced MDX fence".to_string()),
            }
            continue;
        }
        if let Some(text) = body.as_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    if current.is_some() || body.is_some() {
        return Err("unfinished MDX cell".to_string());
    }
    Ok(out)
}

/// The path an owner sees in the file picker.
pub fn sheets_path(root: &Path, id: &str) -> PathBuf {
    root.join(format!("{id}.sheets"))
}
