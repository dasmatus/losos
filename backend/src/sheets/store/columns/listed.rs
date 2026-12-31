//! A sheet's columns as the database lists them.

use super::super::{field_letter, Field, FieldKind};
use crate::cloud::convert::Index;
use losos_db::{params, Connection};

impl Field {
    /// The columns of a sheet, from the left.
    pub(super) fn of_sheet(conn: &Connection, sheet: &str) -> Result<Vec<Self>, String> {
        let mut stmt = conn
            .prepare("SELECT id, sheet, name, kind, position, col FROM fields WHERE sheet = ?1 ORDER BY position")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![sheet], |r| {
                Ok(Self {
                    id: r.get(0)?,
                    sheet: r.get(1)?,
                    name: r.get(2)?,
                    kind: FieldKind::parse(&r.get::<_, String>(3)?).map_err(|why| {
                        losos_db::Error::Column {
                            column: "kind".to_owned(),
                            why,
                        }
                    })?,
                    position: r.get::<_, i64>(4)?.index(),
                    column: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    /// Whether this column was made by a write and still has its letter for
    /// a name: once it is empty again, it may go.
    pub(super) fn is_plain(&self) -> bool {
        self.kind == FieldKind::Any && self.name == field_letter(self.position)
    }
}
