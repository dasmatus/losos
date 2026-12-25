//! Excel conversion. `.xlsx` is a ZIP of XML; `.xls` is an OLE2 compound
//! file holding BIFF8 records. The rules for both are `losos_workbook_core`'s;
//! the ZIP and its XML are read here with the crates the box already ships
//! (zip, quick-xml). No document is opened by an external program and no
//! macro can run. Cell formulas are translated through the same allowlist
//! the sheets engine uses; a formula the grammar cannot express is imported
//! as its text with a note, never as arbitrary SQL.

use crate::sheets::store::{self, FieldKind, Store, Workbook};
pub use losos_workbook_core::excel::notes::ImportNote;
use losos_workbook_core::excel::{budget::Budget, limits::ExcelLimit, xls::Xls};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

mod budget;
mod sheet_xml;
#[cfg(test)]
mod tests;
mod xlsx;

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
    if !meta.is_file() || meta.len() > ExcelLimit::File as u64 {
        return Err("not a regular spreadsheet, or it is too large".to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let (sheets, mut notes) = match ext.as_str() {
        "xlsx" | "xlsm" => xlsx::Xlsx::parse(&bytes, &mut Budget::default())?,
        "xls" => Xls::parse(&bytes, &mut Budget::default())?,
        _ => return Err("use .xlsx, .xlsm or .xls".to_string()),
    };
    if sheets.is_empty() {
        return Err("the workbook has no sheets".to_string());
    }
    let workbook = store::create_workbook(root, name)?;
    let mut store = Store::open(root, workbook.id())?;
    for imported in sheets {
        let sheet = store.create_sheet(imported.name())?;
        let mut fields = Vec::new();
        for (index, header) in imported.headers().iter().enumerate() {
            let kind = infer(imported.values(), index, imported.formulas());
            fields.push(store.add_field(sheet.id(), header, kind)?);
        }
        for (row_index, row) in imported.values().iter().enumerate() {
            // Excel rows are 1-based, and row 1 held the headers.
            let excel_row = (row_index + 2) as u64;
            for (col, value) in row {
                let Some(field) = fields.get(*col) else {
                    continue;
                };
                let cell = (*col, excel_row);
                let formula = imported.formulas().get(&(row_index, *col));
                let stored = if let Some(source) = formula {
                    match losos_sheets_core::Formula::to_sql(source, &format!("s_{}", sheet.id())) {
                        Ok(_) => Value::String(format!("={source}")),
                        Err(e) => {
                            let reason = format!("formula kept as text: {e}");
                            notes.cell(imported.name(), cell, &reason);
                            Value::String(source.clone())
                        }
                    }
                } else {
                    value.clone()
                };
                if let Err(e) = store.set_cell(sheet.id(), excel_row, field.id(), &stored) {
                    notes.cell(imported.name(), cell, &e);
                }
            }
        }
    }
    Ok((workbook, notes.into_list()))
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
