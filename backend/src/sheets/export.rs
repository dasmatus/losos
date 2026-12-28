//! Export a whole workbook as .xlsx (OOXML) or .ods (`OpenDocument`). The
//! files' XML is `losos_workbook_core`'s; the store is read and the ZIP is
//! written here.

use super::store::{Field, FieldKind, Store};
use losos_workbook_core::export::member::Member;
use losos_workbook_core::export::table::{Table, Tables};
use losos_workbook_core::export::{ods::Ods, xlsx::Xlsx};
use losos_workbook_core::shown::ShownField;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

impl Field {
    /// The field as CSV and the exports show it.
    pub(super) fn shown(&self) -> ShownField<'_> {
        ShownField::build()
            .name(self.name())
            .column(self.column())
            .number(self.kind() == FieldKind::Number)
            .done()
    }
}

pub(crate) fn tables(root: &Path, id: &str) -> Result<Vec<Table>, String> {
    let store = Store::open(root, id)?;
    let mut tables = Tables::default();
    for sheet in &store.list_sheets()? {
        let fields = store.fields(sheet.id())?;
        let rows = store.rows(sheet.id())?;
        let shown: Vec<_> = fields.iter().map(Field::shown).collect();
        tables.add(sheet.name(), &shown, &rows);
    }
    tables.finish()
}

/// # Errors
/// When the work it names fails; the error says why.
pub fn workbook_to_xlsx(root: &Path, id: &str) -> Result<Vec<u8>, String> {
    pack(&Xlsx::members(&tables(root, id)?))
}

/// # Errors
/// When the work it names fails; the error says why.
pub fn workbook_to_ods(root: &Path, id: &str) -> Result<Vec<u8>, String> {
    pack(&Ods::members(&tables(root, id)?))
}

fn pack(members: &[Member]) -> Result<Vec<u8>, String> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::<u8>::new()));
    for member in members {
        let compression = if member.stored() {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        let options = SimpleFileOptions::default().compression_method(compression);
        writer
            .start_file(member.name(), options)
            .map_err(|e| e.to_string())?;
        writer
            .write_all(member.contents().as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let cursor = writer.finish().map_err(|e| e.to_string())?;
    Ok(cursor.into_inner())
}
