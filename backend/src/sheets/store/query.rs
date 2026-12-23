//! The SQL view: one read-only SELECT, its answer bounded while `SQLite`
//! makes it.

use super::{db_path, json_value, Store, QUERY_LIMIT};
use rusqlite::limits::Limit;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, Row};
use serde_json::{json, Value};
use std::fmt::Write as _;

#[cfg(test)]
mod tests;

/// The SQL view's bounds, for a box with 4 GiB of memory.
enum QueryLimit {
    /// One value or row; the longest MDX cell is this long too.
    ValueBytes = 1024 * 1024,
    /// A sheet's 256 fields, its row number and some to compute.
    Columns = 300,
    /// The statement's own text, which bounds how many values it builds.
    SqlBytes = 16 * 1024,
    /// Everything one answer holds.
    AnswerBytes = 16 * 1024 * 1024,
}

/// A BLOB as text, one string however long it is.
pub(super) struct BlobText;

impl BlobText {
    /// The BLOB as SQL writes it, `X'0AFF'`.
    pub(super) fn literal(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2 + 3);
        out.push_str("X'");
        for byte in bytes {
            let _ = write!(out, "{byte:02X}");
        }
        out.push('\'');
        out
    }
}

/// How much more one answer may hold.
struct AnswerRoom {
    left: usize,
}

impl AnswerRoom {
    /// The JSON one value takes, near enough, without making it.
    fn size(value: ValueRef<'_>) -> usize {
        match value {
            ValueRef::Null | ValueRef::Integer(_) | ValueRef::Real(_) => size_of::<Value>(),
            ValueRef::Text(text) => size_of::<Value>() + text.len(),
            ValueRef::Blob(bytes) => size_of::<Value>() + bytes.len() * 2,
        }
    }

    /// One row as JSON, each value measured before it is copied.
    fn row(&mut self, row: &Row<'_>, count: usize) -> Result<Value, String> {
        (0..count)
            .map(|column| {
                let value = row.get_ref(column).map_err(|e| e.to_string())?;
                self.left = self
                    .left
                    .checked_sub(Self::size(value))
                    .ok_or_else(|| "the answer is too large; ask for less at once".to_string())?;
                row.get(column).map(json_value).map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array)
    }
}

impl Store {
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
        // `pragma_writable_schema` is a pragma too: each part of a name counts.
        let words = lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        for token in words.flat_map(|w| std::iter::once(w).chain(w.split('_'))) {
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
    /// A query that is refused or too large, or a database error.
    pub fn query(&self, sql: &str) -> Result<Value, String> {
        self.query_within(sql, QueryLimit::AnswerBytes as usize)
    }

    /// A read-only connection on which `SQLite` itself refuses a value, a
    /// result set or a statement past [`QueryLimit`].
    fn query_connection(&self) -> Result<Connection, String> {
        // db_path checks the id: nothing the caller sent becomes a path.
        let conn = Connection::open_with_flags(
            db_path(&self.root, &self.id)?,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA query_only=ON;")
            .map_err(|e| e.to_string())?;
        for (limit, most) in [
            (Limit::SQLITE_LIMIT_LENGTH, QueryLimit::ValueBytes as i32),
            (Limit::SQLITE_LIMIT_COLUMN, QueryLimit::Columns as i32),
            (Limit::SQLITE_LIMIT_SQL_LENGTH, QueryLimit::SqlBytes as i32),
        ] {
            conn.set_limit(limit, most).map_err(|e| e.to_string())?;
        }
        Ok(conn)
    }

    /// The query's answer, refused once it holds more than `most` bytes.
    fn query_within(&self, sql: &str, most: usize) -> Result<Value, String> {
        let text = sql.trim();
        Self::is_safe_readonly_query(text)?;
        let conn = self.query_connection()?;
        // The owner's SELECT: checked above, read-only, checked once prepared.
        let mut stmt = conn.prepare(text).map_err(|e| e.to_string())?;
        if !stmt.readonly() {
            return Err("only a read-only query is allowed".to_string());
        }
        let columns = stmt
            .column_names()
            .map(|name| Value::String(name.to_string()))
            .collect::<Vec<_>>();
        let mut room = AnswerRoom { left: most };
        let mut rows = Vec::new();
        let mut found = stmt.query([]).map_err(|e| e.to_string())?;
        let mut truncated = false;
        while let Some(row) = found.next().map_err(|e| e.to_string())? {
            if rows.len() == QUERY_LIMIT {
                truncated = true;
                break;
            }
            rows.push(room.row(row, columns.len())?);
        }
        Ok(json!({ "columns": columns, "rows": rows, "truncated": truncated }))
    }
}
