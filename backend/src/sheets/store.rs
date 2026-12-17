//! The data layer. One workbook is one SQLite (libSQL-readable) file; a
//! sheet is a table and a field is a real column. Names people choose never
//! reach SQL: every table and column is a generated identifier, and the
//! human names live in `fields`, so a quote in a header cannot become a
//! statement.

mod charts;
mod grid;
mod shift;
use crate::cloud::convert::{Index, Signed, Unsigned};
use rand::Rng;
use rusqlite::types::Value as Sql;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// How many rows the query view shows in one answer.
pub const QUERY_LIMIT: usize = 500;

/// The MDX chart node's four types. A sheet chart is the same figure with a
/// local range instead of an external src.
pub const CHART_TYPES: [&str; 4] = ["bar", "line", "area", "pie"];

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Workbook {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Sheet {
    pub id: String,
    pub name: String,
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
            _ => Err(format!("unknown field kind {s}")),
        }
    }

    fn sql_type(self) -> &'static str {
        match self {
            Self::Number => "REAL",
            Self::Boolean => "INTEGER",
            _ => "TEXT",
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Field {
    pub id: String,
    pub sheet: String,
    pub name: String,
    pub kind: FieldKind,
    pub position: usize,
    /// The generated SQL column; never shown as a user-facing name.
    pub column: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Cell {
    pub row: u64,
    pub field: String,
    pub raw: Value,
    pub value: Value,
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
    let n: u64 = rand::thread_rng().gen();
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

fn db_path(root: &Path, id: &str) -> Result<PathBuf, String> {
    id_ok(id)?;
    Ok(root.join(format!("{id}.db")))
}

/// Creates a workbook file and its metadata in `root`, which must exist.
/// # Errors
/// A workbook, sheet or row that is not there, or a database error.
pub fn create_workbook(root: &Path, name: &str) -> Result<Workbook, String> {
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let id = safe_id();
    let conn = Connection::open(db_path(root, &id)?).map_err(|e| e.to_string())?;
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

pub(crate) fn list_workbooks(root: &Path) -> Result<Vec<Workbook>, String> {
    let mut out = Vec::new();
    let entries = fs::read_dir(root).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".db") else {
            continue;
        };
        if id_ok(id).is_err() {
            continue;
        }
        let conn = Connection::open_with_flags(entry.path(), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| e.to_string())?;
        let name: String = conn
            .query_row(
                "SELECT value FROM sheets_meta WHERE key = 'name'",
                [],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| id.to_string());
        out.push(Workbook {
            id: id.to_string(),
            name,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub struct Store {
    conn: Connection,
    root: PathBuf,
    id: String,
}

impl Store {
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn open(root: &Path, id: &str) -> Result<Self, String> {
        id_ok(id)?;
        let path = db_path(root, id)?;
        if !path.exists() {
            return Err("no such workbook".to_string());
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS cell_styles (
               sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
               style TEXT NOT NULL, PRIMARY KEY (sheet, row, field));
             CREATE TABLE IF NOT EXISTS cell_merges (
               sheet TEXT NOT NULL, row INTEGER NOT NULL, field TEXT NOT NULL,
               rowspan INTEGER NOT NULL, colspan INTEGER NOT NULL,
               PRIMARY KEY (sheet, row, field));
             CREATE TABLE IF NOT EXISTS cell_charts (
               id TEXT PRIMARY KEY, sheet TEXT NOT NULL, definition TEXT NOT NULL);",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self {
            conn,
            root: root.to_path_buf(),
            id: id.to_string(),
        })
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

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn fields(&self, sheet: &str) -> Result<Vec<Field>, String> {
        let _ = table(sheet)?;
        let mut stmt = self
            .conn
            .prepare("SELECT id, sheet, name, kind, position, col FROM fields WHERE sheet = ?1 ORDER BY position")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![sheet], |r| {
                Ok(Field {
                    id: r.get(0)?,
                    sheet: r.get(1)?,
                    name: r.get(2)?,
                    kind: FieldKind::parse(&r.get::<_, String>(3)?)
                        .map_err(rusqlite::Error::InvalidColumnName)?,
                    position: r.get::<_, i64>(4)?.index(),
                    column: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Adds a typed column. `kind` is one of text, number, boolean, date,
    /// formula or mdx.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn add_field(&mut self, sheet: &str, name: &str, kind: FieldKind) -> Result<Field, String> {
        let t = table(sheet)?;
        if self.sheet_exists(sheet).is_err() {
            return Err("no such sheet".to_string());
        }
        let fields = self.fields(sheet)?;
        if fields.len() >= 256 {
            return Err("a sheet may have at most 256 fields".to_string());
        }
        let id = safe_id();
        let column = format!("c{}", fields.len());
        let name = clean_name(name, "Column");
        self.conn
            .execute_batch(&format!(
                "ALTER TABLE \"{t}\" ADD COLUMN \"{column}\" {};
                 INSERT INTO fields (id, sheet, name, kind, position, col)
                   VALUES ('{id}', '{sheet}', '{}', '{}', {}, '{column}');",
                kind.sql_type(),
                name.replace('\'', "''"),
                kind.as_str(),
                fields.len().signed()
            ))
            .map_err(|e| e.to_string())?;
        Ok(Field {
            id,
            sheet: sheet.to_string(),
            name,
            kind,
            position: fields.len(),
            column,
        })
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

    /// Writes one cell. A formula is checked against the expression
    /// allowlist before it is stored, so a hostile spreadsheet cannot write
    /// SQL into a cell.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn set_cell(
        &mut self,
        sheet: &str,
        row: u64,
        field_id: &str,
        value: &Value,
    ) -> Result<Cell, String> {
        let t = table(sheet)?;
        let field = self
            .fields(sheet)?
            .into_iter()
            .find(|f| f.id == field_id)
            .ok_or_else(|| "no such field".to_string())?;
        if row == 0 || row > 1_000_000 {
            return Err("row out of range".to_string());
        }
        let raw = coerce(value, field.kind)?;
        if field.kind == FieldKind::Formula {
            let text = raw.as_str().unwrap_or_default();
            if !text.starts_with('=') {
                return Err("a formula must start with =".to_string());
            }
            losos_sheets_core::to_sql(text, &t)?;
        }
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            &format!("INSERT OR IGNORE INTO \"{t}\" (\"_row\") VALUES (?1)"),
            params![row.signed()],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            &format!(
                "UPDATE \"{t}\" SET \"{}\" = ?1 WHERE \"_row\" = ?2",
                field.column
            ),
            params![sql_value(&raw)?, row.signed()],
        )
        .map_err(|e| e.to_string())?;
        if field.kind == FieldKind::Mdx {
            let source = raw.as_str().unwrap_or_default().to_string();
            if source.len() > 1024 * 1024 {
                return Err("MDX cell is too large".to_string());
            }
            tx.execute(
                "INSERT INTO mdx_docs (sheet, row, col, source) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (sheet, row, col) DO UPDATE SET source = excluded.source",
                params![sheet, row.signed(), field.column, source],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Cell {
            row,
            field: field.id,
            raw: raw.clone(),
            value: raw,
        })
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
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        for (row, field, style) in &prepared {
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
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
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

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn remove_field(&mut self, sheet: &str, field: &str) -> Result<Value, String> {
        let t = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field)?;
        let found = self
            .fields(sheet)?
            .into_iter()
            .find(|f| f.id == field)
            .ok_or_else(|| "no such field".to_string())?;
        if self.fields(sheet)?.len() <= 1 {
            return Err("at least one column is required".to_string());
        }
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            &format!("ALTER TABLE \"{t}\" DROP COLUMN \"{}\"", found.column),
            [],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM fields WHERE id = ?1", params![field])
            .map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM cell_styles WHERE sheet = ?1 AND field = ?2",
            params![sheet, field],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM cell_merges WHERE sheet = ?1", params![sheet])
            .map_err(|e| e.to_string())?;
        // A chart pointing at a removed column would draw a gap, so it goes
        // with the column rather than silently losing its series.
        let charts: Vec<(String, String)> = tx
            .prepare("SELECT id, definition FROM cell_charts WHERE sheet = ?1")
            .and_then(|mut statement| {
                statement
                    .query_map(params![sheet], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                    })?
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|e| e.to_string())?;
        for (chart_id, stored) in charts {
            let definition: Value = match serde_json::from_str(&stored) {
                Ok(value) => value,
                Err(_) => continue,
            };
            let uses_field = definition["range"]["fields"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(field)));
            if uses_field {
                tx.execute("DELETE FROM cell_charts WHERE id = ?1", params![chart_id])
                    .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    fn frozen_flag(&self, sheet: &str, axis: &str) -> Result<bool, String> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM sheets_meta WHERE key = ?1",
                params![format!("frozen:{sheet}:{axis}")],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(value.as_deref() == Some("1"))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn frozen(&self, sheet: &str) -> Result<(bool, bool), String> {
        let _ = table(sheet)?;
        Ok((
            self.frozen_flag(sheet, "row")?,
            self.frozen_flag(sheet, "column")?,
        ))
    }

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn set_frozen(
        &mut self,
        sheet: &str,
        row: Option<bool>,
        column: Option<bool>,
    ) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        for (axis, value) in [("row", row), ("column", column)] {
            if let Some(on) = value {
                tx.execute(
                    "INSERT INTO sheets_meta (key, value) VALUES (?1, ?2)
                     ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                    params![format!("frozen:{sheet}:{axis}"), if on { "1" } else { "0" }],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        let (frozen_row, frozen_column) = self.frozen(sheet)?;
        Ok(json!({ "frozenRow": frozen_row, "frozenColumn": frozen_column }))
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
        let column = fields
            .iter()
            .position(|f| f.id == field_id)
            .ok_or_else(|| "no such field".to_string())?;
        if column + colspan.index() > fields.len() || row + rowspan > 1_000_001 {
            return Err("the merge exceeds the sheet".to_string());
        }
        for (at_row, at_field, height, width) in self.merges(sheet)? {
            let Some(at_col) = fields.iter().position(|f| f.id == at_field) else {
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
            for (c, field) in fields.iter().enumerate().skip(column).take(colspan.index()) {
                if r == row && c == column {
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
        self.conn
            .execute(
                "DELETE FROM cell_merges WHERE sheet = ?1 AND row = ?2 AND field = ?3",
                params![sheet, row.signed(), field_id],
            )
            .map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// A plain CSV view of the same grid, with human column names. Values
    /// are escaped before quoting, never interpreted by the service.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn csv(&self, sheet: &str) -> Result<String, String> {
        let fields = self.fields(sheet)?;
        let escape = |text: &str| -> String {
            if text.contains(',')
                || text.contains('"')
                || text.contains('\n')
                || text.contains('\r')
            {
                format!("\"{}\"", text.replace('"', "\"\""))
            } else {
                text.to_string()
            }
        };
        let mut out = fields
            .iter()
            .map(|f| escape(&f.name))
            .collect::<Vec<_>>()
            .join(",");
        out.push('\n');
        for row in self.rows(sheet)? {
            let line = fields
                .iter()
                .map(|f| {
                    let raw = row
                        .get("cells")
                        .and_then(|c| c.get(&f.column))
                        .and_then(|c| c.get("value").or_else(|| c.get("raw")))
                        .cloned()
                        .unwrap_or(Value::Null);
                    let text = match raw {
                        Value::Null => String::new(),
                        Value::String(s) => s,
                        other => other.to_string(),
                    };
                    escape(&text)
                })
                .collect::<Vec<_>>()
                .join(",");
            out.push_str(&line);
            out.push('\n');
        }
        Ok(out)
    }

    fn token_is_forbidden(token: &str) -> bool {
        matches!(
            token,
            "insert"
                | "update"
                | "delete"
                | "drop"
                | "alter"
                | "create"
                | "attach"
                | "detach"
                | "pragma"
                | "replace"
                | "trigger"
                | "vacuum"
                | "reindex"
                | "writable_schema"
                | "load_extension"
        )
    }

    fn is_safe_readonly_query(text: &str) -> Result<(), String> {
        if text.is_empty() || text.contains(';') {
            return Err("one SELECT statement, without a semicolon".to_string());
        }
        // A comment could hide a second statement from validation.
        if text.contains("--") || text.contains("/*") || text.contains("*/") {
            return Err("SQL comments are not allowed in a query".to_string());
        }
        let lower = text.to_ascii_lowercase();
        let first = lower.split_whitespace().next().unwrap_or_default();
        if first != "select" && first != "with" {
            return Err("only SELECT is allowed".to_string());
        }
        for token in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if Self::token_is_forbidden(token) {
                return Err(format!("{token} is not allowed in a query"));
            }
        }
        Ok(())
    }

    /// The SQL view. Only a single SELECT/WITH is accepted, on a read-only
    /// connection with `query_only` set, so an owner exploring data cannot
    /// change it and an imported workbook cannot carry a statement.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn query(&self, sql: &str) -> Result<Value, String> {
        let text = sql.trim();
        Self::is_safe_readonly_query(text)?;
        // db_path validates the id at the use site; no caller-controlled
        // string is ever joined into a filesystem path here.
        let conn = Connection::open_with_flags(
            db_path(&self.root, &self.id)?,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA query_only=ON;")
            .map_err(|e| e.to_string())?;
        // Preparing the owner's SELECT is inherent to a user-facing query
        // view. It is constrained by the read-only connection, query_only,
        // the single-statement/comment checks and the keyword deny-list
        // above, and asserted again on the prepared statement itself.
        // lgtm[rust/sql-injection] validated user SQL on a read-only connection
        let mut stmt = conn.prepare(text).map_err(|e| e.to_string())?;
        if !stmt.readonly() {
            return Err("only a read-only query is allowed".to_string());
        }
        let count = stmt.column_names().len();
        let columns = stmt
            .column_names()
            .map(|s| Value::String(s.to_string()))
            .collect::<Vec<_>>();
        let mut rows = Vec::new();
        let mut mapped = stmt
            .query_map([], |r| {
                (0..count)
                    .map(|i| Ok(json_value(r.get(i)?)))
                    .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|e| e.to_string())?;
        for row in mapped.by_ref().take(QUERY_LIMIT) {
            rows.push(Value::Array(row.map_err(|e| e.to_string())?));
        }
        let truncated = mapped.next().is_some();
        Ok(json!({ "columns": columns, "rows": rows, "truncated": truncated }))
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

    /// Closes the connection and returns the workbook file's bytes, for
    /// export. The WAL is checkpointed first so the file stands alone.
    pub(crate) fn into_bytes(self) -> Result<Vec<u8>, String> {
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|e| e.to_string())?;
        drop(self.conn);
        fs::read(db_path(&self.root, &self.id)?).map_err(|e| e.to_string())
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
        }
    }
}

fn coerce(value: &Value, kind: FieldKind) -> Result<Value, String> {
    Ok(match kind {
        FieldKind::Number => match value {
            Value::Number(_) => value.clone(),
            Value::String(s) => {
                let n = s.parse::<f64>().map_err(|_| "not a number".to_string())?;
                Value::from(n)
            }
            _ => return Err("not a number".to_string()),
        },
        FieldKind::Boolean => match value {
            Value::Bool(b) => Value::Bool(*b),
            Value::Number(n) => Value::Bool(n.as_f64().unwrap_or(0.0) != 0.0),
            Value::String(s) => Value::Bool(s == "true" || s == "1"),
            _ => return Err("not a boolean".to_string()),
        },
        FieldKind::Formula | FieldKind::Mdx | FieldKind::Text | FieldKind::Date => match value {
            Value::String(s) => Value::String(s.clone()),
            Value::Number(n) => Value::String(n.to_string()),
            Value::Bool(b) => Value::String(b.to_string()),
            _ => return Err("expected text".to_string()),
        },
    })
}

fn sql_value(v: &Value) -> Result<Sql, String> {
    Ok(match v {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer(i64::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(i) => Sql::Integer(i),
            None => Sql::Real(n.as_f64().ok_or_else(|| "bad number".to_string())?),
        },
        Value::String(s) => Sql::Text(s.clone()),
        Value::Array(_) | Value::Object(_) => {
            return Err("a cell cannot hold an object".to_string())
        }
    })
}

fn json_value(v: Sql) -> Value {
    match v {
        Sql::Null => Value::Null,
        Sql::Integer(i) => Value::Number(i.into()),
        Sql::Real(f) => serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number),
        Sql::Text(s) => Value::String(s),
        Sql::Blob(b) => Value::Array(b.into_iter().map(|n| Value::Number(n.into())).collect()),
    }
}

/// Used by the archive importer: writes a validated database file into a new
/// workbook without executing anything in it.
pub(crate) fn install_database(root: &Path, id: &str, bytes: &[u8]) -> Result<(), String> {
    id_ok(id)?;
    if bytes.len() < 16 || &bytes[..16] != b"SQLite format 3\0" {
        return Err("workbook.db is not a SQLite database".to_string());
    }
    let path = db_path(root, id)?;
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
