//! Excel conversion. `.xlsx` is a ZIP of XML; `.xls` is an OLE2 compound
//! file holding BIFF8 records. Both are read here with the crates the box
//! already ships (zip, quick-xml) plus a small BIFF8 reader — no document
//! is opened by an external program and no macro can run. Cell formulas are
//! translated through the same allowlist the sheets engine uses; a formula
//! the grammar cannot express is imported as its text with a note, never as
//! arbitrary SQL.

use crate::sheets::store::{self, FieldKind, Store, Workbook};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

mod biff;
mod ole;
mod sheet_xml;
mod xlsx;

/// The largest spreadsheet file accepted.
pub const MAX_EXCEL: u64 = 64 * 1024 * 1024;
const MAX_SHEETS: usize = 64;
const MAX_ROWS: usize = 50_000;
const MAX_COLS: usize = 256;

#[derive(Clone, Debug, Serialize)]
pub struct ImportNote {
    pub sheet: String,
    pub cell: Option<String>,
    pub message: String,
}

#[derive(Default)]
struct Imported {
    name: String,
    headers: Vec<String>,
    values: Vec<BTreeMap<usize, Value>>,
    formulas: BTreeMap<(usize, usize), String>,
}

/// Reads an Excel workbook into a native `.db` one: the new workbook and a
/// note per cell the grammar could not carry.
/// # Errors
/// When the work it names fails; the error says why.
pub fn import_excel(
    path: &Path,
    root: &Path,
    name: &str,
) -> Result<(Workbook, Vec<ImportNote>), String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > MAX_EXCEL {
        return Err("not a regular spreadsheet, or it is too large".to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let (sheets, mut notes) = match ext.as_str() {
        "xlsx" | "xlsm" => xlsx::Xlsx::parse(&bytes)?,
        "xls" => parse_xls(&bytes)?,
        _ => return Err("use .xlsx, .xlsm or .xls".to_string()),
    };
    if sheets.is_empty() {
        return Err("the workbook has no sheets".to_string());
    }
    let workbook = store::create_workbook(root, name)?;
    let mut store = Store::open(root, &workbook.id)?;
    for imported in sheets {
        let sheet = store.create_sheet(&imported.name)?;
        let mut fields = Vec::new();
        for (index, header) in imported.headers.iter().enumerate() {
            let kind = infer(&imported.values, index, &imported.formulas);
            fields.push(store.add_field(&sheet.id, header, kind)?);
        }
        for (row_index, row) in imported.values.iter().enumerate() {
            // Excel rows are 1-based, and row 1 held the headers.
            let excel_row = (row_index + 2) as u64;
            for (col, value) in row {
                let Some(field) = fields.get(*col) else {
                    continue;
                };
                let formula = imported.formulas.get(&(row_index, *col));
                let stored = if let Some(source) = formula {
                    match losos_sheets_core::Formula::to_sql(source, &format!("s_{}", sheet.id)) {
                        Ok(_) => Value::String(format!("={source}")),
                        Err(e) => {
                            notes.push(ImportNote {
                                sheet: imported.name.clone(),
                                cell: Some(format!("{}{}", col_name(*col), excel_row)),
                                message: format!("formula kept as text: {e}"),
                            });
                            Value::String(source.clone())
                        }
                    }
                } else {
                    value.clone()
                };
                if let Err(e) = store.set_cell(&sheet.id, excel_row, &field.id, &stored) {
                    notes.push(ImportNote {
                        sheet: imported.name.clone(),
                        cell: Some(format!("{}{}", col_name(*col), excel_row)),
                        message: e,
                    });
                }
            }
        }
    }
    Ok((workbook, notes))
}

fn infer(
    rows: &[BTreeMap<usize, Value>],
    col: usize,
    formulas: &BTreeMap<(usize, usize), String>,
) -> FieldKind {
    let mut kinds = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        if formulas.contains_key(&(index, col)) {
            kinds.insert(FieldKind::Formula);
        }
        match row.get(&col) {
            Some(Value::Number(_)) => {
                kinds.insert(FieldKind::Number);
            }
            Some(Value::Bool(_)) => {
                kinds.insert(FieldKind::Boolean);
            }
            Some(Value::String(s)) if s.len() == 10 && s.as_bytes().get(4) == Some(&b'-') => {
                kinds.insert(FieldKind::Date);
            }
            Some(Value::String(_)) => {
                kinds.insert(FieldKind::Text);
            }
            _ => {}
        }
    }
    if kinds.contains(&FieldKind::Formula) {
        FieldKind::Formula
    } else if kinds.len() == 1 {
        *kinds.iter().next().unwrap_or(&FieldKind::Text)
    } else {
        FieldKind::Text
    }
}

fn col_name(mut n: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(char::from(b'A' + u8::try_from(n % 26).unwrap_or(0)));
        n /= 26;
        if n == 0 {
            break;
        }
        n -= 1;
    }
    out.into_iter().rev().collect()
}

fn col_index(letters: &str) -> Result<usize, String> {
    let mut n = 0usize;
    for c in letters.bytes() {
        if !c.is_ascii_uppercase() {
            return Err("not a column reference".to_string());
        }
        n = n * 26 + (c - b'A' + 1) as usize;
    }
    if n == 0 || n > MAX_COLS {
        return Err("column out of range".to_string());
    }
    Ok(n - 1)
}

fn reference(cell: &str) -> Result<(usize, usize), String> {
    let digits = cell
        .trim_start_matches(|c: char| c.is_ascii_alphabetic())
        .parse::<usize>()
        .map_err(|_| "bad cell reference".to_string())?;
    let letters = &cell[..cell.len() - digits.to_string().len()];
    Ok((col_index(letters)?, digits))
}

fn attrs(e: &quick_xml::events::BytesStart<'_>) -> BTreeMap<String, String> {
    e.attributes()
        .filter_map(Result::ok)
        .map(|a| (a.key.as_ref().to_string(), a.value.as_ref().to_string()))
        .collect()
}

fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or(name).to_string()
}

fn text_of(e: &quick_xml::events::BytesText<'_>) -> String {
    let raw = e.as_ref();
    raw.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// The five XML entities and numeric character references, as quick-xml 0.42
/// reports them in `Event::GeneralRef` rather than expanding them into text.
fn resolve_ref(name: &str) -> Option<String> {
    match name {
        "amp" => Some("&".into()),
        "lt" => Some("<".into()),
        "gt" => Some(">".into()),
        "quot" => Some("\"".into()),
        "apos" => Some("'".into()),
        n if n.starts_with("#x") => u32::from_str_radix(&n[2..], 16)
            .ok()
            .and_then(char::from_u32)
            .map(String::from),
        n if n.starts_with('#') => n[1..]
            .parse()
            .ok()
            .and_then(char::from_u32)
            .map(String::from),
        _ => None,
    }
}

/// Resolves a relationship target to a member under `xl/`, refusing any
/// attempt to walk out of the archive.
fn zip_path(target: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    for part in target.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts
                    .pop()
                    .ok_or_else(|| "zip path escapes xl/".to_string())?;
            }
            other if other.contains('\\') || other.contains('\0') => {
                return Err("unsafe zip path".to_string());
            }
            other => parts.push(other),
        }
    }
    // A relationship target in workbook.xml is relative to xl/, so a
    // plain "worksheets/sheet1.xml" means "xl/worksheets/sheet1.xml".
    if parts.first().copied() != Some("xl") {
        parts.insert(0, "xl");
    }
    Ok(parts.join("/"))
}

fn cell_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

// ── .xls (OLE2 / BIFF8) ────────────────────────────────────────────────────

fn u16le(b: &[u8], at: usize) -> Result<u16, String> {
    let s = b
        .get(at..at + 2)
        .ok_or_else(|| "truncated BIFF".to_string())?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn u32le(b: &[u8], at: usize) -> Result<u32, String> {
    let s = b
        .get(at..at + 4)
        .ok_or_else(|| "truncated BIFF".to_string())?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn u64le(b: &[u8], at: usize) -> Result<u64, String> {
    let s = b
        .get(at..at + 8)
        .ok_or_else(|| "truncated BIFF".to_string())?;
    Ok(u64::from_le_bytes(s.try_into().unwrap()))
}

fn chain(fat: &[u32], start: u32, size: usize, data: &[u8], cap: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut at = start;
    let mut seen = BTreeSet::new();
    while at < 0xFFFF_FFF0 && seen.insert(at) {
        if seen.len() > cap {
            return Err("OLE stream is too long".to_string());
        }
        let begin = (at as usize + 1)
            .checked_mul(size)
            .ok_or_else(|| "bad OLE sector".to_string())?;
        let bytes = data
            .get(begin..begin + size)
            .ok_or_else(|| "OLE sector is out of range".to_string())?;
        out.extend_from_slice(bytes);
        if out.len() > cap * size {
            return Err("OLE stream is too large".to_string());
        }
        at = *fat
            .get(at as usize)
            .ok_or_else(|| "no FAT entry".to_string())?;
    }
    Ok(out)
}

fn biff_string(data: &[u8], at: usize) -> Result<(String, usize), String> {
    let count = u16le(data, at)? as usize;
    let flags = *data
        .get(at + 2)
        .ok_or_else(|| "truncated BIFF string".to_string())?;
    let (text, used) = if flags & 1 == 1 {
        let bytes = data
            .get(at + 3..at + 3 + count * 2)
            .ok_or_else(|| "truncated BIFF string".to_string())?;
        (
            String::from_utf16_lossy(
                &bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_le_bytes(*c))
                    .collect::<Vec<_>>(),
            ),
            count * 2,
        )
    } else {
        let bytes = data
            .get(at + 3..at + 3 + count)
            .ok_or_else(|| "truncated BIFF string".to_string())?;
        (bytes.iter().map(|b| *b as char).collect(), count)
    };
    let mut p = at + 3 + used;
    if flags & 0x08 != 0 {
        let runs = u16le(data, p)? as usize;
        p += 2 + runs * 4;
    }
    if flags & 0x04 != 0 {
        p += 4;
    }
    Ok((text, p.saturating_sub(at)))
}

fn rk(value: u32) -> Value {
    let scaled = value & 2 != 0;
    let integer = value & 1 != 0;
    let n = if integer {
        f64::from(i32::try_from(value >> 2).unwrap_or(0))
    } else {
        f64::from_bits(u64::from(value & 0xFFFF_FFFC) << 32)
    };
    Value::from(if scaled { n / 100.0 } else { n })
}

fn records(stream: &[u8]) -> Result<Vec<(u16, &[u8])>, String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + 4 <= stream.len() {
        let id = u16le(stream, pos)?;
        let len = u16le(stream, pos + 2)? as usize;
        let start = pos + 4;
        let data = stream
            .get(start..start + len)
            .ok_or_else(|| "truncated BIFF record".to_string())?;
        pos = start + len;
        out.push((id, data));
        if out.len() > 200_000 {
            return Err("too many BIFF records".to_string());
        }
    }
    Ok(out)
}

fn parse_xls(bytes: &[u8]) -> Result<(Vec<Imported>, Vec<ImportNote>), String> {
    let stream = ole::Ole::workbook(bytes)?;
    let sheets = biff::Biff::parse(&stream)?;
    let mut notes = Vec::new();
    // Notes are produced while reading records; keep them on the first
    // sheet so the owner sees why a cached value is there.
    {
        let names: Vec<String> = sheets.iter().map(|s| s.name.clone()).collect();
        for name in names {
            notes.push(ImportNote {
                sheet: name,
                cell: None,
                message:
                    ".xls formulas were imported as cached values; save as .xlsx to translate them"
                        .to_string(),
            });
        }
    }
    Ok((sheets, notes))
}
