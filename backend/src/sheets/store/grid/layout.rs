//! What the grid lays over the values: styles and merges.

use super::super::{Field, Store};
use crate::cloud::convert::{Index, Unsigned};
use losos_db::params;
use serde_json::{json, Value};

impl Store {
    /// Styles are additive metadata: older workbooks have no rows here,
    /// and a cell without a row simply reads back unstyled.
    pub(super) fn lay_styles(
        &self,
        sheet: &str,
        fields: &[Field],
        out: &mut [Value],
    ) -> Result<(), String> {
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
                    r.get("_row").and_then(Value::as_u64) == Some(row_number.max(0).unsigned())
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
        Ok(())
    }

    /// A merge is drawn once, by its anchor. Covered cells are marked so
    /// the grid can skip them without losing the underlying typed value.
    pub(super) fn lay_merges(
        &self,
        sheet: &str,
        fields: &[Field],
        out: &mut [Value],
    ) -> Result<(), String> {
        for (at_row, field_id, height, width) in self.merges(sheet)? {
            let Some(anchor) = fields.iter().find(|f| f.id == field_id) else {
                continue;
            };
            let covered = anchor.position..anchor.position + width.index();
            for r in at_row..at_row + height {
                let Some(row) = out.iter_mut().find(|item| {
                    item.get("_row").and_then(Value::as_u64) == Some(r.max(0).unsigned())
                }) else {
                    continue;
                };
                let Some(cells) = row.get_mut("cells").and_then(Value::as_object_mut) else {
                    continue;
                };
                for field in fields.iter().filter(|f| covered.contains(&f.position)) {
                    if !cells.contains_key(&field.column) {
                        cells.insert(
                            field.column.clone(),
                            json!({ "raw": Value::Null, "value": Value::Null }),
                        );
                    }
                    if let Some(cell) = cells.get_mut(&field.column).and_then(Value::as_object_mut)
                    {
                        if r == at_row && field.position == anchor.position {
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
        Ok(())
    }
}
