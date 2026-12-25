//! The workbooks of a folder, by name.

use super::{id_ok, Workbook, WorkbookFile};
use std::fs;
use std::path::Path;

impl Workbook {
    /// Every workbook in `root`. One that does not open goes by its id.
    pub(crate) fn all(root: &Path) -> Result<Vec<Self>, String> {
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
            // Opening makes a missing file, and a refused import is gone again.
            let file = WorkbookFile::of(root, id)?;
            if !file.exists() {
                continue;
            }
            // One workbook that does not open must not hide the others.
            let name: String = file
                .open()
                .and_then(|conn| {
                    conn.query_row(
                        "SELECT value FROM sheets_meta WHERE key = 'name'",
                        [],
                        |r| r.get(0),
                    )
                    .map_err(|e| e.to_string())
                })
                .unwrap_or_else(|why| {
                    tracing::warn!("workbook {id} was not read: {why}");
                    id.to_string()
                });
            out.push(Self {
                id: id.to_string(),
                name,
            });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }
}
