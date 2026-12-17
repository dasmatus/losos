//! A sheet's charts: only their definitions; the values stay in the cells.

use super::{clean_name, id_ok, new_id, table, Store, CHART_TYPES};
use crate::cloud::convert::Index;
use rusqlite::params;
use serde_json::{json, Value};

impl Store {
    /// Charts: only the definition is stored, the values stay in the typed
    /// cells, so a live edit shows without a second copy. Its field ids are
    /// the generated column ids, which survive an export and import.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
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
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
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
        if (end - start + 1).index() * columns.len() > 500 {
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

    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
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
}
