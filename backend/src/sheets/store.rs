//! The data layer. One workbook is one file in SQLite's format; a
//! sheet is a table and a field is a real column. Names people choose never
//! reach SQL: every table and column is a generated identifier, and the
//! human names live in `fields`, so a quote in a header cannot become a
//! statement.

mod blob;
mod cells;
mod charts;
mod columns;
mod csv;
mod file;
mod frozen;
mod grid;
mod list;
mod looks;
mod shift;
use crate::cloud::convert::{Index, Signed, Unsigned};
pub(crate) use file::WorkbookFile;
use losos_db::Value as Sql;
use losos_db::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use rand::RngExt;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// The MDX chart node's four types. A sheet chart is the same figure with a
/// local range instead of an external src.
pub const CHART_TYPES: [&str; 4] = ["bar", "line", "area", "pie"];

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get, take(id), new)]
pub struct Workbook {
    id: String,
    name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct Sheet {
    id: String,
    name: String,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    /// Plain text.
    Text,
    /// A number stored as REAL.
    Number,
    /// A boolean stored as INTEGER.
    Boolean,
    /// An ISO date or datetime, stored as text.
    Date,
    /// A formula whose source starts with `=`; the value is SQL.
    Formula,
    /// MDX source, rendered by `losos-mdx` (never executed).
    Mdx,
    /// Whatever is typed: a number, text or a formula behind `=`. Columns
    /// made by writing in an empty one are this.
    Any,
}

impl FieldKind {
    pub(crate) fn parse(s: &str) -> Result<Self, String> {
        match s {
            "text" => Ok(Self::Text),
            "number" => Ok(Self::Number),
            "boolean" => Ok(Self::Boolean),
            "date" => Ok(Self::Date),
            "formula" => Ok(Self::Formula),
            "mdx" => Ok(Self::Mdx),
            "any" => Ok(Self::Any),
            _ => Err(format!("unknown field kind {s}")),
        }
    }

    fn sql_type(self) -> &'static str {
        match self {
            Self::Number => "REAL",
            Self::Boolean => "INTEGER",
            Self::Any => "",
            _ => "TEXT",
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, losos_fields::Fields)]
#[fields(get(id, name, column), copy(kind))]
pub struct Field {
    id: String,
    sheet: String,
    name: String,
    kind: FieldKind,
    position: usize,
    /// The generated SQL column; never shown as a user-facing name.
    column: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Cell {
    row: u64,
    field: String,
    raw: Value,
    value: Value,
}

/// The spreadsheet letter for a field's position, so an imported formula
/// that says `B2` reads the same row as a formula that says `Qty`.
fn field_letter(position: usize) -> String {
    let mut n = position;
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

fn safe_id() -> String {
    let n: u64 = rand::rng().random();
    format!("{n:016x}")
}

/// A fresh, hex-only id. Used by the importer when a workbook arrives from
/// a `.sheets` file.
pub(crate) fn new_id() -> String {
    safe_id()
}

pub(crate) fn id_ok(id: &str) -> Result<(), String> {
    if id.len() != 16
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("bad workbook or sheet id".to_string());
    }
    Ok(())
}

fn table(sheet: &str) -> Result<String, String> {
    id_ok(sheet)?;
    Ok(format!("s_{sheet}"))
}

/// Creates a workbook file and its metadata in `root`, which must exist.
/// # Errors
/// A workbook, sheet or row that is not there, or a database error.
pub fn create_workbook(root: &Path, name: &str) -> Result<Workbook, String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let id = safe_id();
    let conn = WorkbookFile::of(root, &id)?.open()?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE sheets_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         CREATE TABLE sheets_list (id TEXT PRIMARY KEY, name TEXT NOT NULL);
         CREATE TABLE fields (
           id TEXT PRIMARY KEY, sheet TEXT NOT NULL, name TEXT NOT NULL,
           kind TEXT NOT NULL, position INTEGER NOT NULL, col TEXT NOT NULL);
         CREATE TABLE mdx_docs (
           sheet TEXT NOT NULL, row INTEGER NOT NULL, col TEXT NOT NULL,
           source TEXT NOT NULL, PRIMARY KEY (sheet, row, col));
          CREATE TABLE cell_styles (
            sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
            style TEXT NOT NULL, PRIMARY KEY (sheet, row, field));
          CREATE TABLE cell_merges (
            sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
            rowspan INTEGER NOT NULL, colspan INTEGER NOT NULL,
            PRIMARY KEY (sheet, row, field));
          CREATE TABLE cell_charts (
            id TEXT PRIMARY KEY, sheet TEXT NOT NULL, definition TEXT NOT NULL);",
    )
    .map_err(|e| e.to_string())?;
    let clean = clean_name(name, "Workbook");
    conn.execute(
        "INSERT INTO sheets_meta (key, value) VALUES ('name', ?1)",
        params![clean],
    )
    .map_err(|e| e.to_string())?;
    Ok(Workbook { id, name: clean })
}

pub(crate) fn clean_name(name: &str, fallback: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(120)
        .collect();
    let s = s.trim();
    if s.is_empty() {
        fallback.to_string()
    } else {
        s.to_string()
    }
}

pub struct Store {
    conn: Connection,
    file: WorkbookFile,
    id: String,
}

impl Drop for Store {
    fn drop(&mut self) {
        self.file.trim(&self.conn);
    }
}

impl Store {
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn open(root: &Path, id: &str) -> Result<Self, String> {
        let file = WorkbookFile::of(root, id)?;
        if !file.exists() {
            return Err("no such workbook".to_string());
        }
        let conn = file.open()?;
        conn.execute_batch("PRAGMA foreign_keys=ON")
            .map_err(|e| e.to_string())?;
        looks::Looks::ready(&conn).map_err(|e| e.to_string())?;
        Ok(Self {
            conn,
            file,
            id: id.to_string(),
        })
    }

    /// Begins a change and takes the write lock at once, so two requests
    /// on one workbook wait for each other instead of one being refused.
    fn change(&mut self) -> Result<Transaction<'_>, String> {
        self.conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn name(&self) -> Result<String, String> {
        self.conn
            .query_row(
                "SELECT value FROM sheets_meta WHERE key = 'name'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn create_sheet(&mut self, name: &str) -> Result<Sheet, String> {
        let id = safe_id();
        let name = clean_name(name, "Sheet");
        let table = table(&id)?;
        self.conn
            .execute_batch(&format!(
                "CREATE TABLE \"{table}\" (\"_row\" INTEGER PRIMARY KEY);
                 INSERT INTO sheets_list (id, name) VALUES ('{id}', '{}');",
                name.replace('\'', "''")
            ))
            .map_err(|e| e.to_string())?;
        Ok(Sheet { id, name })
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn list_sheets(&self) -> Result<Vec<Sheet>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM sheets_list ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Sheet {
                    id: r.get(0)?,
                    name: r.get(1)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn sheet_exists(&self, sheet: &str) -> Result<(), String> {
        let found: Option<String> = self
            .conn
            .query_row(
                "SELECT id FROM sheets_list WHERE id = ?1",
                params![sheet],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        found.map(|_| ()).ok_or_else(|| "no such sheet".to_string())
    }

    /// Display options for a cell. Only these keys and values are accepted;
    /// an archive or a request cannot smuggle CSS or arbitrary properties in.
    fn style_json(value: &Value) -> Result<String, String> {
        let object = value
            .as_object()
            .ok_or_else(|| "style must be an object".to_string())?;
        for (key, entry) in object {
            match key.as_str() {
                "bold" | "italic" | "underline" => {
                    if !entry.is_boolean() {
                        return Err(format!("{key} must be true or false"));
                    }
                }
                "color" | "fill" => {
                    let text = entry
                        .as_str()
                        .ok_or_else(|| format!("{key} must be a colour"))?;
                    if !(text.is_empty()
                        || text.len() == 7
                            && text.starts_with('#')
                            && text[1..].bytes().all(|b| b.is_ascii_hexdigit()))
                    {
                        return Err(format!("{key} must be a #rrggbb colour"));
                    }
                }
                "align" => {
                    if !matches!(entry.as_str(), Some("left" | "center" | "right")) {
                        return Err("align must be left, center or right".to_string());
                    }
                }
                "numberFormat" => {
                    if !matches!(
                        entry.as_str(),
                        Some("auto" | "number" | "percent" | "currency" | "date")
                    ) {
                        return Err("unknown number format".to_string());
                    }
                }
                "fontFamily" => {
                    if !matches!(entry.as_str(), Some("sans" | "serif" | "mono")) {
                        return Err("unknown font family".to_string());
                    }
                }
                "fontSize" => {
                    let size = entry
                        .as_u64()
                        .ok_or_else(|| "font size must be a number".to_string())?;
                    if !(8..=24).contains(&size) {
                        return Err("font size must be between 8 and 24".to_string());
                    }
                }
                _ => return Err(format!("unknown style property {key}")),
            }
        }
        if object.len() > 9 {
            return Err("too many style properties".to_string());
        }
        serde_json::to_string(value).map_err(|e| e.to_string())
    }

    /// Applies a bounded batch of style writes. A null style clears a cell.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn set_styles(&mut self, sheet: &str, changes: &Value) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let list = changes
            .as_array()
            .or_else(|| changes.get("changes").and_then(Value::as_array))
            .ok_or_else(|| "changes must be an array".to_string())?;
        if list.len() > 500 {
            return Err("at most 500 styles in one batch".to_string());
        }
        let known: Vec<String> = self.fields(sheet)?.into_iter().map(|f| f.id).collect();
        let mut prepared = Vec::new();
        for change in list {
            let row = change
                .get("row")
                .and_then(Value::as_u64)
                .ok_or_else(|| "row must be a number".to_string())?;
            if row == 0 || row > 1_000_000 {
                return Err("row out of range".to_string());
            }
            let field = change
                .get("field")
                .and_then(Value::as_str)
                .ok_or_else(|| "field is required".to_string())?;
            if !known.iter().any(|id| id == field) {
                return Err("no such field".to_string());
            }
            let style = match change.get("style") {
                None | Some(Value::Null) => None,
                Some(value) => Some(Self::style_json(value)?),
            };
            prepared.push((row, field.to_string(), style));
        }
        let tx = self.change()?;
        let table = table(sheet)?;
        let (mut cleared, mut rows) = (Vec::new(), Vec::new());
        for (row, field, style) in &prepared {
            if style.is_none() {
                cleared.push(field.clone());
                rows.push(*row);
            } else {
                // The grid lays styles over stored rows only.
                tx.execute(
                    &format!("INSERT OR IGNORE INTO \"{table}\" (\"_row\") VALUES (?1)"),
                    params![(*row).signed()],
                )
                .map_err(|e| e.to_string())?;
            }
            match style {
                Some(json) => tx.execute(
                    "INSERT INTO cell_styles (sheet, row, field, style) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT (sheet, row, field) DO UPDATE SET style = excluded.style",
                    params![sheet, (*row).signed(), field, json],
                ),
                None => tx.execute(
                    "DELETE FROM cell_styles WHERE sheet = ?1 AND row = ?2 AND field = ?3",
                    params![sheet, (*row).signed(), field],
                ),
            }
            .map_err(|e| e.to_string())?;
        }
        cleared.sort();
        cleared.dedup();
        columns::Columns::read(&tx, sheet)?.sweep(&cleared, &rows)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn rename_sheet(&mut self, sheet: &str, name: &str) -> Result<Sheet, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let name = clean_name(name, "Sheet");
        self.conn
            .execute(
                "UPDATE sheets_list SET name = ?1 WHERE id = ?2",
                params![name, sheet],
            )
            .map_err(|e| e.to_string())?;
        Ok(Sheet {
            id: sheet.to_string(),
            name,
        })
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn remove_sheet(&mut self, sheet: &str) -> Result<Value, String> {
        let t = table(sheet)?;
        self.sheet_exists(sheet)?;
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM sheets_list", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if count <= 1 {
            return Err("at least one sheet is required".to_string());
        }
        let tx = self.change()?;
        tx.execute(&format!("DROP TABLE \"{t}\""), [])
            .map_err(|e| e.to_string())?;
        for table_name in [
            "fields",
            "mdx_docs",
            "cell_styles",
            "cell_merges",
            "cell_charts",
        ] {
            tx.execute(
                &format!("DELETE FROM {table_name} WHERE sheet = ?1"),
                params![sheet],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.execute("DELETE FROM sheets_list WHERE id = ?1", params![sheet])
            .map_err(|e| e.to_string())?;
        for suffix in ["row", "column"] {
            tx.execute(
                "DELETE FROM sheets_meta WHERE key = ?1",
                params![format!("frozen:{sheet}:{suffix}")],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn rename_field(&mut self, sheet: &str, field: &str, name: &str) -> Result<Field, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field)?;
        let name = clean_name(name, "Column");
        let updated = self
            .conn
            .execute(
                "UPDATE fields SET name = ?1 WHERE sheet = ?2 AND id = ?3",
                params![name, sheet, field],
            )
            .map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err("no such field".to_string());
        }
        self.fields(sheet)?
            .into_iter()
            .find(|f| f.id == field)
            .ok_or_else(|| "no such field".to_string())
    }

    /// The merges of a sheet as (row, field id, rowspan, colspan).
    pub(crate) fn merges(&self, sheet: &str) -> Result<Vec<(i64, String, i64, i64)>, String> {
        let _ = table(sheet)?;
        let mut stmt = self
            .conn
            .prepare("SELECT row, field, rowspan, colspan FROM cell_merges WHERE sheet = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![sheet], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Merges a rectangle into its anchor cell. A merge is refused, rather
    /// than applied, if any covered cell holds a value or a style: a
    /// spreadsheet may never silently drop someone's data to look tidy.
    pub(crate) fn set_merge(
        &mut self,
        sheet: &str,
        row: u64,
        field_id: &str,
        rowspan: u64,
        colspan: u64,
    ) -> Result<Value, String> {
        let t = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field_id)?;
        if row == 0
            || row > 1_000_000
            || !(1..=20).contains(&rowspan)
            || !(1..=20).contains(&colspan)
        {
            return Err("the merge is out of range".to_string());
        }
        if rowspan == 1 && colspan == 1 {
            return Err("a merge needs more than one cell".to_string());
        }
        let fields = self.fields(sheet)?;
        let place = |id: &str| fields.iter().find(|f| f.id == id).map(|f| f.position);
        let column = place(field_id).ok_or_else(|| "no such field".to_string())?;
        if column + colspan.index() > 256 || row + rowspan > 1_000_001 {
            return Err("the merge exceeds the sheet".to_string());
        }
        for (at_row, at_field, height, width) in self.merges(sheet)? {
            let Some(at_col) = place(&at_field) else {
                continue;
            };
            let overlap = (row.signed()) < at_row + height
                && (row.signed() + rowspan.signed()) > at_row
                && (column.signed()) < (at_col.signed() + width)
                && (column.signed() + colspan.signed()) > at_col.signed();
            if overlap {
                return Err("the range overlaps an existing merge".to_string());
            }
        }
        for r in row..row + rowspan {
            for field in &fields {
                let covered = (column..column + colspan.index()).contains(&field.position);
                if !covered || r == row && field.position == column {
                    continue;
                }
                let stored: Option<Sql> = self
                    .conn
                    .query_row(
                        &format!(
                            "SELECT \"{}\" FROM \"{t}\" WHERE \"_row\" = ?1",
                            field.column
                        ),
                        params![r.signed()],
                        |x| x.get(0),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                if stored.is_some_and(|v| !matches!(v, Sql::Null)) {
                    return Err("merge would hide a value".to_string());
                }
                let styled: Option<String> = self
                    .conn
                    .query_row(
                        "SELECT style FROM cell_styles WHERE sheet = ?1 AND row = ?2 AND field = ?3",
                        params![sheet, r.signed(), field.id],
                        |x| x.get(0),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                if styled.is_some() {
                    return Err("merge would hide a style".to_string());
                }
            }
        }
        // The grid lays a merge over a stored row only.
        self.conn
            .execute(
                &format!("INSERT OR IGNORE INTO \"{t}\" (\"_row\") VALUES (?1)"),
                params![row.signed()],
            )
            .map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO cell_merges (sheet, row, field, rowspan, colspan) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![sheet, row.signed(), field_id, rowspan.signed(), colspan.signed()],
            )
            .map_err(|e| e.to_string())?;
        Ok(
            json!({ "ok": true, "row": row, "field": field_id, "rowspan": rowspan, "colspan": colspan }),
        )
    }

    pub(crate) fn clear_merge(
        &mut self,
        sheet: &str,
        row: u64,
        field_id: &str,
    ) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field_id)?;
        let tx = self.change()?;
        tx.execute(
            "DELETE FROM cell_merges WHERE sheet = ?1 AND row = ?2 AND field = ?3",
            params![sheet, row.signed(), field_id],
        )
        .map_err(|e| e.to_string())?;
        columns::Columns::read(&tx, sheet)?.sweep(&[field_id.to_string()], &[row])?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// MDX cells for the archive document, with their coordinates.
    pub(crate) fn mdx_cells(&self, sheet: &str) -> Result<Vec<(String, u64, String)>, String> {
        let _ = table(sheet)?;
        let mut stmt = self
            .conn
            .prepare("SELECT row, col, source FROM mdx_docs WHERE sheet = ?1 ORDER BY row, col")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![sheet], |r| {
                let row: i64 = r.get(0)?;
                Ok((r.get(1)?, row.unsigned(), r.get(2)?))
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Applies an MDX document read from a `.sheets` archive: cells whose
    /// coordinates name a real MDX field and row are written back.
    pub(crate) fn apply_mdx_document(&mut self, source: &str) -> Result<usize, String> {
        let mut at = 0usize;
        let mut applied = 0usize;
        for (sheet, col, row, text) in super::archive::parse_mdx_document(source)? {
            let field = self
                .fields(&sheet)?
                .into_iter()
                .find(|f| f.column == col && f.kind == FieldKind::Mdx);
            let Some(field) = field else {
                continue;
            };
            let t = table(&sheet)?;
            let exists: Option<i64> = self
                .conn
                .query_row(
                    &format!("SELECT \"_row\" FROM \"{t}\" WHERE \"_row\" = ?1"),
                    params![row.signed()],
                    |r| r.get::<_, i64>(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if exists.is_none() {
                continue;
            }
            self.set_cell(&sheet, row, &field.id, &Value::String(text))?;
            applied += 1;
            at += 1;
            if at > 50_000 {
                return Err("too many MDX cells in the document".to_string());
            }
        }
        Ok(applied)
    }

    /// The workbook as it stands now, in a file of its own, for an export.
    /// Someone else's edit at the same moment is in it whole or not at all.
    pub(crate) fn to_bytes(&self) -> Result<Vec<u8>, String> {
        self.file.copy()
    }
}

impl FieldKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Formula => "formula",
            Self::Mdx => "mdx",
            Self::Any => "any",
        }
    }
}

fn json_value(v: Sql) -> Value {
    match v {
        Sql::Null => Value::Null,
        Sql::Integer(i) => Value::Number(i.into()),
        Sql::Real(f) => serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number),
        Sql::Text(s) => Value::String(s),
        Sql::Blob(b) => Value::String(blob::BlobText::literal(&b)),
    }
}
