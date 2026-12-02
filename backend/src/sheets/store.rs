//! The data layer. One workbook is one SQLite (libSQL-readable) file; a
//! sheet is a table and a field is a real column. Names people choose never
//! reach SQL: every table and column is a generated identifier, and the
//! human names live in `fields`, so a quote in a header cannot become a
//! statement.

use rand::Rng;
use rusqlite::types::Value as Sql;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::{json, Value};
use std::collections::BTreeMap;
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
    pub fn parse(s: &str) -> Result<Self, String> {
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
        out.push((b'A' + (n % 26) as u8) as char);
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
pub fn new_id() -> String {
    safe_id()
}

pub fn id_ok(id: &str) -> Result<(), String> {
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

pub fn clean_name(name: &str, fallback: &str) -> String {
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

pub fn list_workbooks(root: &Path) -> Result<Vec<Workbook>, String> {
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

    pub fn name(&self) -> Result<String, String> {
        self.conn
            .query_row(
                "SELECT value FROM sheets_meta WHERE key = 'name'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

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
                    position: r.get::<_, i64>(4)? as usize,
                    column: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Adds a typed column. `kind` is one of text, number, boolean, date,
    /// formula or mdx.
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
                fields.len() as i64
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

    /// The grid view: one object per row, with both the stored source and
    /// the SQL-computed value of each cell. MDX is returned as source; the
    /// browser renders it with the same `losos-mdx` wasm the box uses.
    pub fn rows(&self, sheet: &str) -> Result<Vec<Value>, String> {
        let t = table(sheet)?;
        let fields = self.fields(sheet)?;
        let mut select = vec!["\"_row\"".to_string()];
        for f in &fields {
            select.push(format!("\"{}\"", f.column));
        }
        let sql = format!(
            "SELECT {} FROM \"{t}\" ORDER BY \"_row\" LIMIT {}",
            select.join(", "),
            QUERY_LIMIT * 20
        );
        let mut stmt = self.conn.prepare(&sql).map_err(|e| e.to_string())?;
        let columns: Vec<String> = stmt.column_names().map(str::to_string).collect();
        let mapped = stmt
            .query_map([], |r| {
                let mut row = BTreeMap::new();
                let mut number = 0u64;
                for (i, name) in columns.iter().enumerate() {
                    if name == "_row" {
                        number = match r.get::<_, Sql>(i)? {
                            Sql::Integer(n) => n.max(0) as u64,
                            _ => 0,
                        };
                        continue;
                    }
                    let v = json_value(r.get(i)?);
                    row.insert(name.to_string(), json!({ "raw": v.clone(), "value": v }));
                }
                Ok((number, row))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let mut all = Vec::new();
        for entry in mapped.take(QUERY_LIMIT * 20) {
            let (number, cells) = entry.map_err(|e| e.to_string())?;
            let mut row = BTreeMap::new();
            row.insert("_row".to_string(), json!(number));
            let mut values = serde_json::Map::new();
            for (column, cell) in &cells {
                values.insert(
                    column.clone(),
                    cell.get("raw").cloned().unwrap_or(Value::Null),
                );
            }
            // Formulas people write use the field names they chose. Give
            // the evaluator both those names and the generated columns.
            let named = fields
                .iter()
                .filter_map(|f| {
                    cells
                        .get(&f.column)
                        .and_then(|c| c.get("raw").cloned())
                        .map(|v| (f.name.clone(), v))
                })
                .collect::<Vec<_>>();
            for (name, value) in &named {
                values.insert(name.clone(), value.clone());
            }
            for field in &fields {
                if let Some(value) = cells.get(&field.column).and_then(|c| c.get("raw")) {
                    values.insert(field_letter(field.position), value.clone());
                }
            }
            let mut cells_object: serde_json::Map<String, Value> =
                cells.clone().into_iter().collect();
            for (name, value) in &named {
                let mut cell = serde_json::Map::new();
                cell.insert("raw".to_string(), value.clone());
                cell.insert("value".to_string(), value.clone());
                cells_object.insert(name.clone(), Value::Object(cell));
            }
            row.insert("cells".to_string(), Value::Object(cells_object));
            let map: serde_json::Map<String, Value> = row.into_iter().collect();
            out.push(Value::Object(map));
            values.insert("_row".to_string(), json!(number));
            all.push(Value::Object(values));
        }
        // Values are computed here with the same engine the WASM page uses,
        // so a formula can differ row by row and a cross-row reference sees
        // the committed table, not a snapshot of the first row.
        let table = Value::Array(all.clone());
        for (index, row) in out.iter_mut().enumerate() {
            let Some(number) = row.get("_row").and_then(Value::as_u64) else {
                continue;
            };
            let Some(cells) = row.get_mut("cells").and_then(Value::as_object_mut) else {
                continue;
            };
            for field in fields.iter().filter(|f| f.kind == FieldKind::Formula) {
                let Some(source) = cells
                    .get(&field.column)
                    .and_then(|c| c.get("raw"))
                    .and_then(Value::as_str)
                else {
                    continue;
                };
                let current = &all[index];
                match losos_sheets_core::evaluate(source, &current.to_string(), &table.to_string())
                {
                    Ok(text) => {
                        if let Ok(value) = serde_json::from_str::<Value>(&text) {
                            if let Some(Value::Object(cell)) = cells.get_mut(&field.column) {
                                cell.insert("value".to_string(), value);
                            }
                        }
                    }
                    Err(e) => {
                        if let Some(Value::Object(cell)) = cells.get_mut(&field.column) {
                            cell.insert("error".to_string(), json!(e));
                        }
                        let _ = number;
                    }
                }
            }
        }
        // Styles are additive metadata: older workbooks have no rows here,
        // and a cell without a row simply reads back unstyled.
        let styles = self
            .conn
            .prepare("SELECT row, field, style FROM cell_styles WHERE sheet = ?1")
            .and_then(|mut stmt| {
                stmt.query_map(params![sheet], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()
            })
            .map_err(|e| e.to_string())?;
        for (row_number, field_id, style) in styles {
            if let Some(field) = fields.iter().find(|f| f.id == field_id) {
                if let Some(row) = out.iter_mut().find(|r| {
                    r.get("_row").and_then(Value::as_u64) == Some(row_number.max(0) as u64)
                }) {
                    if let Some(cell) = row
                        .get_mut("cells")
                        .and_then(Value::as_object_mut)
                        .and_then(|cells| cells.get_mut(&field.column))
                        .and_then(Value::as_object_mut)
                    {
                        if let Ok(value) = serde_json::from_str::<Value>(&style) {
                            cell.insert("style".to_string(), value);
                        }
                    }
                }
            }
        }
        // A merge is drawn once, by its anchor. Covered cells are marked so
        // the grid can skip them without losing the underlying typed value.
        for (at_row, field_id, height, width) in self.merges(sheet)? {
            let Some(at_col) = fields.iter().position(|f| f.id == field_id) else {
                continue;
            };
            for r in at_row..at_row + height {
                let Some(row) = out
                    .iter_mut()
                    .find(|item| item.get("_row").and_then(Value::as_u64) == Some(r.max(0) as u64))
                else {
                    continue;
                };
                let Some(cells) = row.get_mut("cells").and_then(Value::as_object_mut) else {
                    continue;
                };
                for c in at_col..at_col + width as usize {
                    let Some(field) = fields.get(c) else {
                        continue;
                    };
                    if !cells.contains_key(&field.column) {
                        cells.insert(
                            field.column.clone(),
                            json!({ "raw": Value::Null, "value": Value::Null }),
                        );
                    }
                    if let Some(cell) = cells.get_mut(&field.column).and_then(Value::as_object_mut)
                    {
                        if r == at_row && c == at_col {
                            cell.insert(
                                "merge".to_string(),
                                json!({ "rowspan": height, "colspan": width }),
                            );
                        } else {
                            cell.insert("merge".to_string(), json!({ "hidden": true }));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// Writes one cell. A formula is checked against the expression
    /// allowlist before it is stored, so a hostile spreadsheet cannot write
    /// SQL into a cell.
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
            params![row as i64],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            &format!(
                "UPDATE \"{t}\" SET \"{}\" = ?1 WHERE \"_row\" = ?2",
                field.column
            ),
            params![sql_value(&raw)?, row as i64],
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
                params![sheet, row as i64, field.column, source],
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
                    if !text.is_empty()
                        && !(text.len() == 7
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
                    params![sheet, *row as i64, field, json],
                ),
                None => tx.execute(
                    "DELETE FROM cell_styles WHERE sheet = ?1 AND row = ?2 AND field = ?3",
                    params![sheet, *row as i64, field],
                ),
            }
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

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

    pub fn frozen(&self, sheet: &str) -> Result<(bool, bool), String> {
        let _ = table(sheet)?;
        Ok((
            self.frozen_flag(sheet, "row")?,
            self.frozen_flag(sheet, "column")?,
        ))
    }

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
    pub fn merges(&self, sheet: &str) -> Result<Vec<(i64, String, i64, i64)>, String> {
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
    pub fn set_merge(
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
        if column + colspan as usize > fields.len() || row + rowspan > 1_000_001 {
            return Err("the merge exceeds the sheet".to_string());
        }
        for (at_row, at_field, height, width) in self.merges(sheet)? {
            let Some(at_col) = fields.iter().position(|f| f.id == at_field) else {
                continue;
            };
            let overlap = (row as i64) < at_row + height
                && (row as i64 + rowspan as i64) > at_row
                && (column as i64) < (at_col as i64 + width)
                && (column as i64 + colspan as i64) > at_col as i64;
            if overlap {
                return Err("the range overlaps an existing merge".to_string());
            }
        }
        for r in row..row + rowspan {
            for (c, field) in fields
                .iter()
                .enumerate()
                .skip(column)
                .take(colspan as usize)
            {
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
                        params![r as i64],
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
                        params![sheet, r as i64, field.id],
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
                params![sheet, row as i64, field_id, rowspan as i64, colspan as i64],
            )
            .map_err(|e| e.to_string())?;
        Ok(
            json!({ "ok": true, "row": row, "field": field_id, "rowspan": rowspan, "colspan": colspan }),
        )
    }

    pub fn clear_merge(&mut self, sheet: &str, row: u64, field_id: &str) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        id_ok(field_id)?;
        self.conn
            .execute(
                "DELETE FROM cell_merges WHERE sheet = ?1 AND row = ?2 AND field = ?3",
                params![sheet, row as i64, field_id],
            )
            .map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// Charts are additive objects inside this database. Only the definition
    /// is stored: the values it draws stay in the typed cells, so a live edit
    /// is reflected without keeping a second copy in sync. The definition's
    /// field ids are the generated column ids, which survive an export/import.
    pub fn charts(&self, sheet: &str) -> Result<Vec<Value>, String> {
        let _ = table(sheet)?;
        let mut stmt = self
            .conn
            .prepare("SELECT id, definition FROM cell_charts WHERE sheet = ?1 ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let entries = stmt
            .query_map(params![sheet], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for entry in entries {
            let (id, stored) = entry.map_err(|e| e.to_string())?;
            let mut definition: Value = serde_json::from_str(&stored).map_err(|e| e.to_string())?;
            let object = definition
                .as_object_mut()
                .ok_or_else(|| "bad chart definition".to_string())?;
            object.insert("id".to_string(), json!(id));
            object.insert("sheet".to_string(), json!(sheet));
            out.push(Value::Object(object.clone()));
        }
        Ok(out)
    }

    /// Writes one bounded chart definition. A request may omit the id to have
    /// one assigned, or send an existing 16-hex id to replace that chart.
    pub fn set_chart(&mut self, sheet: &str, value: &Value) -> Result<Value, String> {
        let _ = table(sheet)?;
        self.sheet_exists(sheet)?;
        let known: Vec<String> = self.fields(sheet)?.into_iter().map(|f| f.id).collect();
        let id = match value.get("id") {
            None | Some(Value::Null) => None,
            Some(Value::String(id)) if id_ok(id).is_ok() => Some(id.clone()),
            _ => return Err("bad chart id".to_string()),
        };
        let chart_type = value.get("type").and_then(Value::as_str).unwrap_or("");
        if !CHART_TYPES.contains(&chart_type) {
            return Err("unknown chart type".to_string());
        }
        // An empty title stays empty: the figure's label is translated by
        // the UI, not frozen into the workbook as English text.
        let title = clean_name(value.get("title").and_then(Value::as_str).unwrap_or(""), "");
        let range = value
            .get("range")
            .and_then(Value::as_object)
            .ok_or_else(|| "chart range is required".to_string())?;
        let start = range
            .get("startRow")
            .and_then(Value::as_u64)
            .ok_or_else(|| "chart start row must be a number".to_string())?;
        let end = range
            .get("endRow")
            .and_then(Value::as_u64)
            .ok_or_else(|| "chart end row must be a number".to_string())?;
        if start == 0 || end < start || end > 1_000_000 || end - start >= 500 {
            return Err("chart range is out of bounds".to_string());
        }
        let ids = range
            .get("fields")
            .and_then(Value::as_array)
            .ok_or_else(|| "chart fields are required".to_string())?;
        if ids.is_empty() || ids.len() > 20 {
            return Err("a chart needs between 1 and 20 fields".to_string());
        }
        let mut columns = Vec::new();
        for entry in ids {
            let field = entry
                .as_str()
                .ok_or_else(|| "chart field must be an id".to_string())?;
            id_ok(field)?;
            if !known.iter().any(|id| id == field) {
                return Err("no such field".to_string());
            }
            if columns.iter().any(|id| id == field) {
                return Err("duplicate field in chart".to_string());
            }
            columns.push(field.to_string());
        }
        if (end - start + 1) as usize * columns.len() > 500 {
            return Err("chart range is too large".to_string());
        }
        let definition = json!({
            "type": chart_type,
            "title": title,
            "range": { "startRow": start, "endRow": end, "fields": columns.clone() },
        });
        let stored = serde_json::to_string(&definition).map_err(|e| e.to_string())?;
        if stored.len() > 4096 {
            return Err("chart definition is too large".to_string());
        }
        let count: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM cell_charts WHERE sheet = ?1",
                params![sheet],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if count >= 30 && id.is_none() {
            return Err("too many charts on this sheet".to_string());
        }
        let id = id.unwrap_or_else(new_id);
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO cell_charts (id, sheet, definition) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET sheet = excluded.sheet, definition = excluded.definition",
            params![id, sheet, stored],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({
            "id": id,
            "sheet": sheet,
            "type": chart_type,
            "title": title,
            "range": { "startRow": start, "endRow": end, "fields": columns },
        }))
    }

    pub fn remove_chart(&mut self, sheet: &str, id: &str) -> Result<Value, String> {
        let _ = table(sheet)?;
        id_ok(id)?;
        self.conn
            .execute(
                "DELETE FROM cell_charts WHERE sheet = ?1 AND id = ?2",
                params![sheet, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true }))
    }

    /// Inserts a blank row above `row`, or deletes `row` and closes the gap.
    /// The table and column names are generated identifiers; the row number
    /// is always a bound parameter. Styles and MDX sources carry row
    /// coordinates, so they move with the row in the same transaction.
    pub fn shift_row(&mut self, sheet: &str, row: u64, insert: bool) -> Result<Value, String> {
        let t = table(sheet)?;
        self.sheet_exists(sheet)?;
        if row == 0 || row > 1_000_000 {
            return Err("row out of range".to_string());
        }
        let highest: Option<i64> = self
            .conn
            .query_row(&format!("SELECT MAX(\"_row\") FROM \"{t}\""), [], |r| {
                r.get(0)
            })
            .map_err(|e| e.to_string())?;
        if insert && highest.unwrap_or(0) >= 1_000_000 {
            return Err("too many rows".to_string());
        }
        let tx = self.conn.transaction().map_err(|e| e.to_string())?;
        if insert {
            // `_row` is a primary key, and SQLite walks an UPDATE in ascending
            // order, so `_row = _row + 1` would collide with the row already
            // sitting at the next number. Move the tail past every legal row
            // first, then bring it back one lower. The guard above keeps the
            // highest row below 1_000_000, so the two halves cannot meet.
            const MOVE: i64 = 1_000_000;
            tx.execute(
                &format!("UPDATE \"{t}\" SET \"_row\" = \"_row\" + ?1 WHERE \"_row\" >= ?2"),
                params![MOVE, row as i64],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                &format!("UPDATE \"{t}\" SET \"_row\" = \"_row\" - ?1 WHERE \"_row\" >= ?2"),
                params![MOVE - 1, row as i64 + MOVE],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                &format!("DELETE FROM \"{t}\" WHERE \"_row\" = ?1"),
                params![row as i64],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                &format!("UPDATE \"{t}\" SET \"_row\" = \"_row\" - 1 WHERE \"_row\" > ?1"),
                params![row as i64],
            )
            .map_err(|e| e.to_string())?;
        }
        for (select, delete, insert_sql, table_name) in [
            (
                "SELECT row, field, style FROM cell_styles WHERE sheet = ?1 AND row >= ?2",
                "DELETE FROM cell_styles WHERE sheet = ?1 AND row >= ?2",
                "INSERT OR REPLACE INTO cell_styles (sheet, row, field, style) VALUES (?1, ?2, ?3, ?4)",
                "styles",
            ),
            (
                "SELECT row, col, source FROM mdx_docs WHERE sheet = ?1 AND row >= ?2",
                "DELETE FROM mdx_docs WHERE sheet = ?1 AND row >= ?2",
                "INSERT OR REPLACE INTO mdx_docs (sheet, row, col, source) VALUES (?1, ?2, ?3, ?4)",
                "mdx",
            ),
        ] {
            let entries: Vec<(i64, String, String)> = tx
                .prepare(select)
                .and_then(|mut statement| {
                    statement
                        .query_map(params![sheet, row as i64], |r| {
                            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                        })?
                        .collect::<Result<Vec<_>, _>>()
                })
                .map_err(|e| e.to_string())?;
            tx.execute(delete, params![sheet, row as i64])
                .map_err(|e| e.to_string())?;
            for (at, column, value) in entries {
                if !insert && at == row as i64 {
                    continue;
                }
                let next = if insert { at + 1 } else { at - 1 };
                if table_name == "styles" && value.len() > 4096 {
                    return Err("style is too large".to_string());
                }
                tx.execute(insert_sql, params![sheet, next, column, value])
                    .map_err(|e| e.to_string())?;
            }
        }
        if insert {
            tx.execute(
                "UPDATE cell_merges SET row = row + 1 WHERE sheet = ?1 AND row >= ?2",
                params![sheet, row as i64],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                "DELETE FROM cell_merges WHERE sheet = ?1 AND row = ?2",
                params![sheet, row as i64],
            )
            .map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE cell_merges SET row = row - 1 WHERE sheet = ?1 AND row > ?2",
                params![sheet, row as i64],
            )
            .map_err(|e| e.to_string())?;
        }
        // A chart's window follows the rows it covers. A range emptied by a
        // delete is dropped rather than left pointing at the wrong values.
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
            let Ok(mut definition) = serde_json::from_str::<Value>(&stored) else {
                continue;
            };
            let Some(range) = definition.get_mut("range").and_then(Value::as_object_mut) else {
                continue;
            };
            let Some(start) = range.get("startRow").and_then(Value::as_u64) else {
                continue;
            };
            let Some(end) = range.get("endRow").and_then(Value::as_u64) else {
                continue;
            };
            let next_start = if insert {
                if start >= row {
                    start + 1
                } else {
                    start
                }
            } else if start > row {
                start - 1
            } else {
                start
            };
            let next_end = if insert {
                if end >= row {
                    end + 1
                } else {
                    end
                }
            } else if end >= row {
                end - 1
            } else {
                end
            };
            if next_start == 0 || next_end < next_start {
                tx.execute("DELETE FROM cell_charts WHERE id = ?1", params![chart_id])
                    .map_err(|e| e.to_string())?;
                continue;
            }
            range.insert("startRow".to_string(), json!(next_start));
            range.insert("endRow".to_string(), json!(next_end));
            let updated = serde_json::to_string(&definition).map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE cell_charts SET definition = ?1 WHERE id = ?2",
                params![updated, chart_id],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(json!({ "ok": true, "row": row }))
    }

    /// A plain CSV view of the same grid, with human column names. Values
    /// are escaped before quoting, never interpreted by the service.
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
    pub fn mdx_cells(&self, sheet: &str) -> Result<Vec<(String, u64, String)>, String> {
        let _ = table(sheet)?;
        let mut stmt = self
            .conn
            .prepare("SELECT row, col, source FROM mdx_docs WHERE sheet = ?1 ORDER BY row, col")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![sheet], |r| {
                let row: i64 = r.get(0)?;
                Ok((r.get(1)?, row as u64, r.get(2)?))
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Applies an MDX document read from a `.sheets` archive: cells whose
    /// coordinates name a real MDX field and row are written back.
    pub fn apply_mdx_document(&mut self, source: &str) -> Result<usize, String> {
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
                    params![row as i64],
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
    pub fn into_bytes(self) -> Result<Vec<u8>, String> {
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
        Value::Bool(b) => Sql::Integer(if *b { 1 } else { 0 }),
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
        Sql::Real(f) => serde_json::Number::from_f64(f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Sql::Text(s) => Value::String(s),
        Sql::Blob(b) => Value::Array(b.into_iter().map(|n| Value::Number(n.into())).collect()),
    }
}

/// Used by the archive importer: writes a validated database file into a new
/// workbook without executing anything in it.
pub fn install_database(root: &Path, id: &str, bytes: &[u8]) -> Result<(), String> {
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

pub fn workbook_path(root: &Path, id: &str) -> Result<PathBuf, String> {
    db_path(root, id)
}
