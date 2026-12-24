//! The grid view of a sheet: its rows read, its formulas computed, its
//! styles and merges laid on.

use super::{field_letter, json_value, table, Field, Store};
use crate::cloud::convert::Unsigned;
use formulas::Formulas;
use rusqlite::types::Value as Sql;
use serde_json::{json, Value};
use std::collections::BTreeMap;

mod formulas;
mod layout;
mod reads;

/// A row as read: its number and each column's `raw` and `value`.
type RawRow = (u64, BTreeMap<String, Value>);

/// How much of a sheet the grid shows.
enum GridLimit {
    Rows = 10_000,
}

impl Store {
    /// The grid view: one object per row, with both the stored source and
    /// the SQL-computed value of each cell. MDX is returned as source; the
    /// browser renders it with the same `losos-mdx` wasm the box uses.
    /// # Errors
    /// A workbook, sheet or row that is not there, or a database error.
    pub fn rows(&self, sheet: &str) -> Result<Vec<Value>, String> {
        let t = table(sheet)?;
        let fields = self.fields(sheet)?;
        let read = self.read_rows(&t, &fields)?;
        let (mut out, all) = Self::grid_of(&fields, read);
        Formulas::new(all).fill(&fields, &mut out);
        self.lay_styles(sheet, &fields, &mut out)?;
        self.lay_merges(sheet, &fields, &mut out)?;
        Ok(out)
    }

    /// Each row of the sheet's table, up to the grid's limit.
    fn read_rows(&self, table: &str, fields: &[Field]) -> Result<Vec<RawRow>, String> {
        let mut select = vec!["\"_row\"".to_string()];
        for f in fields {
            select.push(format!("\"{}\"", f.column));
        }
        let sql = format!(
            "SELECT {} FROM \"{table}\" ORDER BY \"_row\" LIMIT {}",
            select.join(", "),
            GridLimit::Rows as usize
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
                            Sql::Integer(n) => n.max(0).unsigned(),
                            _ => 0,
                        };
                        continue;
                    }
                    let v = json_value(r.get(i)?);
                    row.insert(name.clone(), json!({ "raw": v.clone(), "value": v }));
                }
                Ok((number, row))
            })
            .map_err(|e| e.to_string())?;
        mapped
            .take(GridLimit::Rows as usize)
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())
    }

    /// The grid's rows, and each row's values as formulas name them.
    fn grid_of(fields: &[Field], read: Vec<RawRow>) -> (Vec<Value>, Vec<Value>) {
        let mut out = Vec::new();
        let mut all = Vec::new();
        for (number, cells) in read {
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
            for field in fields {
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
        (out, all)
    }
}
