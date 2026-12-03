//! Excel conversion. `.xlsx` is a ZIP of XML; `.xls` is an OLE2 compound
//! file holding BIFF8 records. Both are read here with the crates the box
//! already ships (zip, quick-xml) plus a small BIFF8 reader — no document
//! is opened by an external program and no macro can run. Cell formulas are
//! translated through the same allowlist the sheets engine uses; a formula
//! the grammar cannot express is imported as its text with a note, never as
//! arbitrary SQL.

use crate::sheets::store::{self, FieldKind, Store, Workbook};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Cursor;
use std::path::Path;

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

/// Reads an Excel workbook and writes a native `.db` workbook. The result
/// is the new workbook and one note per cell the grammar could not carry.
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
        "xlsx" | "xlsm" => parse_xlsx(&bytes)?,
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
            for (col, value) in row.iter() {
                let Some(field) = fields.get(*col) else {
                    continue;
                };
                let formula = imported.formulas.get(&(row_index, *col));
                let stored = if let Some(source) = formula {
                    match losos_sheets_core::to_sql(source, &format!("s_{}", sheet.id)) {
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
        out.push((b'A' + (n % 26) as u8) as char);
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

fn parse_xlsx(bytes: &[u8]) -> Result<(Vec<Imported>, Vec<ImportNote>), String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if zip.len() > 2048 {
        return Err("too many entries in the spreadsheet".to_string());
    }
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.size() > MAX_EXCEL {
            return Err("a spreadsheet entry is too large".to_string());
        }
    }
    let mut read = |name: &str| -> Result<Vec<u8>, String> {
        let mut entry = zip.by_name(name).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut out).map_err(|e| e.to_string())?;
        if out.len() as u64 > MAX_EXCEL {
            return Err("a spreadsheet entry is too large".to_string());
        }
        Ok(out)
    };

    // Shared strings: the concatenation of every <t> in an <si>.
    let mut shared = Vec::new();
    if let Ok(xml) = read("xl/sharedStrings.xml") {
        let mut r = Reader::from_reader(Cursor::new(xml));
        let mut buf = Vec::new();
        let mut in_si = false;
        let mut in_t = false;
        let mut one = String::new();
        loop {
            match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
                Event::Start(e) => {
                    let name = local(e.name().as_ref());
                    if name == "si" {
                        in_si = true;
                        one.clear();
                    }
                    if name == "t" && in_si {
                        in_t = true;
                    }
                }
                Event::Text(e) if in_t => one.push_str(&text_of(&e)),
                Event::GeneralRef(r) if in_t => {
                    if let Some(value) = resolve_ref(r.as_ref()) {
                        one.push_str(&value);
                    }
                }
                Event::End(e) => {
                    let name = local(e.name().as_ref());
                    if name == "t" {
                        in_t = false;
                    }
                    if name == "si" {
                        in_si = false;
                        shared.push(std::mem::take(&mut one));
                    }
                }
                Event::Eof => break,
                _ => {}
            }
            buf.clear();
        }
    }

    // Names and relationship ids from workbook.xml.
    let workbook = read("xl/workbook.xml").map_err(|_| "no xl/workbook.xml".to_string())?;
    let mut names: Vec<(String, String)> = Vec::new();
    let mut r = Reader::from_reader(Cursor::new(workbook));
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Start(e) | Event::Empty(e) if local(e.name().as_ref()) == "sheet" => {
                let a = attrs(&e);
                let name = a
                    .get("name")
                    .cloned()
                    .unwrap_or_else(|| "Sheet".to_string());
                let rid = a
                    .iter()
                    .find(|(k, _)| k.as_str() == "id" || k.ends_with(":id"))
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default();
                names.push((name, rid));
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    let rels =
        read("xl/_rels/workbook.xml.rels").map_err(|_| "no workbook relationships".to_string())?;
    let mut links: BTreeMap<String, String> = BTreeMap::new();
    let mut r = Reader::from_reader(Cursor::new(rels));
    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Empty(e) | Event::Start(e) if local(e.name().as_ref()) == "Relationship" => {
                let a = attrs(&e);
                if let (Some(id), Some(target)) = (a.get("Id"), a.get("Target")) {
                    links.insert(id.clone(), zip_path(target)?);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    let mut out = Vec::new();
    let mut notes = Vec::new();
    for (name, rid) in names.iter().take(MAX_SHEETS) {
        let path = links
            .get(rid)
            .ok_or_else(|| format!("no relationship for sheet {name}"))?;
        let xml = read(path)?;
        out.push(parse_sheet_xml(name, &xml, &shared, &mut notes)?);
    }
    Ok((out, notes))
}

fn parse_sheet_xml(
    name: &str,
    xml: &[u8],
    shared: &[String],
    notes: &mut Vec<ImportNote>,
) -> Result<Imported, String> {
    let mut r = Reader::from_reader(Cursor::new(xml));
    let mut buf = Vec::new();
    let mut in_cell = false;
    let mut capture = String::new();
    let mut cell_col = 0usize;
    let mut cell_row = 0usize;
    let mut cell_type = String::new();
    let mut cell_value = String::new();
    let mut cell_formula = String::new();
    let mut row = 1usize;
    let mut rows: Vec<BTreeMap<usize, Value>> = Vec::new();
    let mut formulas = BTreeMap::new();
    loop {
        match r.read_event_into(&mut buf).map_err(|e| e.to_string())? {
            Event::Start(e) => {
                let tag = local(e.name().as_ref());
                match tag.as_str() {
                    "row" => {
                        row = attrs(&e)
                            .get("r")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(rows.len() + 1);
                    }
                    "c" => {
                        let a = attrs(&e);
                        let ref_name = a.get("r").cloned().unwrap_or_default();
                        (cell_col, cell_row) = if ref_name.is_empty() {
                            (0, row)
                        } else {
                            reference(&ref_name).map_err(|e| format!("{name}: {e}"))?
                        };
                        cell_type = a.get("t").cloned().unwrap_or_default();
                        cell_value.clear();
                        cell_formula.clear();
                        in_cell = true;
                    }
                    "v" | "t" | "f" if in_cell => capture = tag,
                    _ => {}
                }
            }
            Event::Text(e) if !capture.is_empty() => {
                let value = text_of(&e);
                match capture.as_str() {
                    "v" => cell_value.push_str(&value),
                    "f" => cell_formula.push_str(&value),
                    "t" => cell_value.push_str(&value),
                    _ => {}
                }
            }
            Event::GeneralRef(r) if !capture.is_empty() => {
                if let Some(value) = resolve_ref(r.as_ref()) {
                    match capture.as_str() {
                        "v" | "t" => cell_value.push_str(&value),
                        "f" => cell_formula.push_str(&value),
                        _ => {}
                    }
                }
            }
            Event::End(e) => {
                let tag = local(e.name().as_ref());
                match tag.as_str() {
                    "v" | "t" | "f" => capture.clear(),
                    "c" if in_cell => {
                        in_cell = false;
                        if cell_col >= MAX_COLS || cell_row == 0 || cell_row > MAX_ROWS {
                            return Err(format!("{name}: cell outside the supported grid"));
                        }
                        let index = cell_row - 1;
                        while rows.len() <= index {
                            rows.push(BTreeMap::new());
                        }
                        let value = match cell_type.as_str() {
                            "s" => shared
                                .get(cell_value.parse::<usize>().unwrap_or(usize::MAX))
                                .map(|s| Value::String(s.clone()))
                                .unwrap_or(Value::Null),
                            "b" => Value::Bool(
                                cell_value == "1" || cell_value.eq_ignore_ascii_case("true"),
                            ),
                            "str" | "e" | "d" => Value::String(cell_value.clone()),
                            "inlineStr" => Value::String(cell_value.clone()),
                            _ => cell_value
                                .parse::<f64>()
                                .map(Value::from)
                                .unwrap_or_else(|_| Value::String(cell_value.clone())),
                        };
                        rows[index].insert(cell_col, value);
                        if !cell_formula.is_empty() {
                            formulas.insert((index, cell_col), cell_formula.trim().to_string());
                        }
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    if rows.is_empty() {
        notes.push(ImportNote {
            sheet: name.to_string(),
            cell: None,
            message: "empty sheet".to_string(),
        });
    }
    let headers = rows
        .first()
        .map(|first| {
            (0..MAX_COLS)
                .filter_map(|i| first.get(&i).map(cell_text))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let headers = if headers.is_empty() {
        (0..rows.first().map(|r| r.len()).unwrap_or(0))
            .map(|i| format!("Column {}", i + 1))
            .collect()
    } else {
        headers
    };
    let values = if rows.is_empty() {
        Vec::new()
    } else {
        rows[1..].to_vec()
    };
    // Header names are dropped from the formula map, which is indexed from
    // the first data row.
    let formulas = formulas
        .into_iter()
        .filter(|((row, _), _)| *row > 0)
        .map(|((row, col), f)| ((row - 1, col), f))
        .collect();
    Ok(Imported {
        name: name.to_string(),
        headers,
        values,
        formulas,
    })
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
    while at < 0xFFFFFFF0 && seen.insert(at) {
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

/// Reads the `Workbook` stream out of an OLE2 compound file. Both regular
/// and mini streams are handled; the directory walk is a bounded scan of
/// directory sectors, not a recursive tree.
fn workbook_stream(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 512 || bytes[..8] != [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
        return Err("not an OLE2 spreadsheet".to_string());
    }
    let shift = u16le(bytes, 0x1E)?;
    let mini_shift = u16le(bytes, 0x20)?;
    if !(7..=12).contains(&shift) || !(6..=10).contains(&mini_shift) {
        return Err("unsupported OLE sector size".to_string());
    }
    let sector = 1usize << shift;
    let mini = 1usize << mini_shift;
    let fat_count = u32le(bytes, 0x2C)? as usize;
    let dir_start = u32le(bytes, 0x30)?;
    let cutoff = u32le(bytes, 0x38)? as usize;
    let mini_fat_start = u32le(bytes, 0x3C)?;
    let mini_fat_count = u32le(bytes, 0x40)? as usize;
    if fat_count > 4096 || mini_fat_count > 4096 {
        return Err("too many OLE FAT sectors".to_string());
    }
    let mut difat = (0..109)
        .filter_map(|i| u32le(bytes, 0x4C + i * 4).ok())
        .filter(|v| *v < 0xFFFFFFF0)
        .collect::<Vec<_>>();
    let mut next_difat = u32le(bytes, 0x4C + 109 * 4)?;
    let mut guard = 0;
    while next_difat < 0xFFFFFFF0 && guard < 4096 {
        let begin = (next_difat as usize + 1) * sector;
        let s = bytes
            .get(begin..begin + sector)
            .ok_or_else(|| "DIFAT sector is out of range".to_string())?;
        for i in 0..sector / 4 - 1 {
            let v = u32le(s, i * 4)?;
            if v < 0xFFFFFFF0 {
                difat.push(v);
            }
        }
        next_difat = u32le(s, sector - 4)?;
        guard += 1;
    }
    let mut fat = Vec::new();
    for s in difat.into_iter().take(fat_count) {
        let begin = (s as usize + 1) * sector;
        let block = bytes
            .get(begin..begin + sector)
            .ok_or_else(|| "FAT sector is out of range".to_string())?;
        for i in 0..sector / 4 {
            fat.push(u32le(block, i * 4)?);
        }
    }
    if fat.is_empty() {
        return Err("no OLE FAT".to_string());
    }
    let dir = chain(&fat, dir_start, sector, bytes, 4096)?;
    let mut found: Option<(u32, u64)> = None;
    let mut root: Option<(u32, u64)> = None;
    for entry in dir.as_chunks::<128>().0 {
        let len = u16le(entry, 64)? as usize;
        if !(2..=64).contains(&len) {
            continue;
        }
        let utf16 = entry
            .get(..len - 2)
            .ok_or_else(|| "bad directory name".to_string())?;
        let name = String::from_utf16_lossy(
            &utf16
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .collect::<Vec<_>>(),
        );
        let start = u32le(entry, 116)?;
        let size = u64le(entry, 120)?;
        let kind = entry.get(66).copied().unwrap_or(0);
        if kind == 5 && name == "Root Entry" {
            root = Some((start, size));
        }
        if kind == 2 && (name == "Workbook" || name == "Book") {
            found = Some((start, size));
        }
    }
    let (start, size) = found.ok_or_else(|| "no Workbook stream in the file".to_string())?;
    let size = usize::try_from(size).map_err(|_| "workbook stream is too large".to_string())?;
    if size > MAX_EXCEL as usize {
        return Err("workbook stream is too large".to_string());
    }
    if size >= cutoff {
        let mut data = chain(&fat, start, sector, bytes, MAX_EXCEL as usize / sector + 1)?;
        data.truncate(size);
        return Ok(data);
    }
    let (root_start, root_size) = root.ok_or_else(|| "no OLE root entry".to_string())?;
    let root_size = usize::try_from(root_size).map_err(|_| "bad root stream".to_string())?;
    let mut mini_stream = chain(
        &fat,
        root_start,
        sector,
        bytes,
        MAX_EXCEL as usize / sector + 1,
    )?;
    mini_stream.truncate(root_size);
    let mut mini_fat = Vec::new();
    let mut at = mini_fat_start;
    let mut guard = 0;
    while at < 0xFFFFFFF0 && guard < mini_fat_count + 1 {
        let begin = (at as usize + 1) * sector;
        let block = bytes
            .get(begin..begin + sector)
            .ok_or_else(|| "mini FAT sector is out of range".to_string())?;
        for i in 0..sector / 4 {
            mini_fat.push(u32le(block, i * 4)?);
        }
        at = *fat
            .get(at as usize)
            .ok_or_else(|| "no mini FAT entry".to_string())?;
        guard += 1;
    }
    let mut out = Vec::new();
    at = start;
    let mut seen = BTreeSet::new();
    while at < 0xFFFFFFF0 && seen.insert(at) {
        let begin = at as usize * mini;
        let s = mini_stream
            .get(begin..begin + mini)
            .ok_or_else(|| "mini sector is out of range".to_string())?;
        out.extend_from_slice(s);
        at = *mini_fat
            .get(at as usize)
            .ok_or_else(|| "no mini chain".to_string())?;
    }
    out.truncate(size);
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
        (value >> 2) as i32 as f64
    } else {
        f64::from_bits(((value & 0xFFFFFFFC) as u64) << 32)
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

type Grid = BTreeMap<usize, BTreeMap<usize, Value>>;

fn put(grids: &mut [Grid], sheet: usize, row: usize, col: usize, value: Value) {
    if sheet >= grids.len() || row >= MAX_ROWS || col >= MAX_COLS {
        return;
    }
    grids[sheet].entry(row).or_default().insert(col, value);
}

/// Two passes: the shared-string table can appear after a cell record in a
/// file written by some tools, so it is collected before values are read.
fn parse_biff(stream: &[u8]) -> Result<Vec<Imported>, String> {
    let records = records(stream)?;
    let mut names = Vec::new();
    let mut sst_raw: Vec<u8> = Vec::new();
    let mut in_sst = false;
    for (id, data) in &records {
        match *id {
            0x003C if in_sst => sst_raw.extend_from_slice(data),
            0x00FC => {
                in_sst = true;
                sst_raw.clear();
                sst_raw.extend_from_slice(data);
            }
            0x0085 => {
                let (name, _) = biff_string(data, 8)?;
                names.push(name);
            }
            _ => in_sst = false,
        }
    }
    let mut shared = Vec::new();
    if !sst_raw.is_empty() {
        let total = u32le(&sst_raw, 0)? as usize;
        let mut at = 4usize;
        for _ in 0..total.min(MAX_ROWS) {
            let (text, used) = biff_string(&sst_raw, at)?;
            if used == 0 {
                break;
            }
            shared.push(Value::String(text));
            at += used;
        }
    }
    let mut grids: Vec<Grid> = Vec::new();
    let mut notes = Vec::new();
    let mut current = 0usize;
    for (id, data) in &records {
        if *id == 0x0809 && u16le(data, 2)? == 0x0010 {
            current = grids.len();
            grids.push(Grid::new());
            continue;
        }
        match *id {
            0x00FD => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let value = shared
                    .get(u32le(data, 6)? as usize)
                    .cloned()
                    .unwrap_or(Value::Null);
                put(&mut grids, current, row, col, value);
            }
            0x0203 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                put(
                    &mut grids,
                    current,
                    row,
                    col,
                    Value::from(f64::from_bits(u64le(data, 6)?)),
                );
            }
            0x027E => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                put(&mut grids, current, row, col, rk(u32le(data, 6)?));
            }
            0x00BD => {
                let row = u16le(data, 0)? as usize;
                let first = u16le(data, 2)? as usize;
                let last = u16le(data, 4)? as usize;
                for col in first..=last.min(first + MAX_COLS - 1) {
                    if let Ok(v) = u32le(data, 6 + (col - first) * 6 + 2) {
                        put(&mut grids, current, row, col, rk(v));
                    }
                }
            }
            0x0204 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let (text, _) = biff_string(data, 6)?;
                put(&mut grids, current, row, col, Value::String(text));
            }
            0x0205 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let (byte, kind) = (
                    data.get(6).copied().unwrap_or(0),
                    data.get(7).copied().unwrap_or(0),
                );
                let value = if kind == 0 {
                    Value::Bool(byte != 0)
                } else {
                    Value::String(format!("Excel error {byte}"))
                };
                put(&mut grids, current, row, col, value);
            }
            0x0006 => {
                let (row, col) = (u16le(data, 0)? as usize, u16le(data, 2)? as usize);
                let bits = u64le(data, 6)?;
                let cached = if bits & 0xFFFF000000000000 == 0xFFFF000000000000 {
                    Value::Null
                } else {
                    Value::from(f64::from_bits(bits))
                };
                put(&mut grids, current, row, col, cached);
                notes.push(ImportNote {
                    sheet: names
                        .get(current)
                        .cloned()
                        .unwrap_or_else(|| format!("Sheet {}", current + 1)),
                    cell: Some(format!("{}{}", col_name(col), row + 1)),
                    message: ".xls: formula kept as its cached value; re-enter it to translate"
                        .to_string(),
                });
            }
            _ => {}
        }
    }
    grids.truncate(MAX_SHEETS);
    let mut out = Vec::new();
    for (index, grid) in grids.into_iter().enumerate() {
        let name = names
            .get(index)
            .cloned()
            .unwrap_or_else(|| format!("Sheet {}", index + 1));
        let max_col = grid
            .values()
            .flat_map(|r| r.keys().copied())
            .max()
            .unwrap_or(0);
        let headers = (0..=max_col)
            .map(|col| {
                grid.get(&0)
                    .and_then(|r| r.get(&col))
                    .map(cell_text)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("Column {}", col + 1))
            })
            .collect();
        let values = grid
            .iter()
            .filter(|(row, _)| **row > 0)
            .map(|(_, r)| r.clone())
            .collect();
        out.push(Imported {
            name,
            headers,
            values,
            formulas: BTreeMap::new(),
        });
    }
    Ok(out)
}

fn parse_xls(bytes: &[u8]) -> Result<(Vec<Imported>, Vec<ImportNote>), String> {
    let stream = workbook_stream(bytes)?;
    let sheets = parse_biff(&stream)?;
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
