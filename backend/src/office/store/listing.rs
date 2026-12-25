//! The documents of a folder.

use super::{valid_name, DirStore, Listed, StoreError};
use std::path::Path;

impl DirStore {
    /// Every file under the folder, with its id and its folder (`/`-separated,
    /// empty at the top), sorted by folder and name. Dot files, symlinks and
    /// names that could not be ids are left out, as [`Self::path`] would
    /// refuse them; so is anything more than eight folders down.
    pub(crate) fn list(&self) -> Result<Vec<Listed>, StoreError> {
        let mut out = Vec::new();
        self.walk(&self.root, "", 0, &mut out)?;
        out.sort_by(|a, b| (&a.folder, &a.info.name).cmp(&(&b.folder, &b.info.name)));
        Ok(out)
    }

    pub(super) fn walk(
        &self,
        dir: &Path,
        folder: &str,
        depth: u32,
        out: &mut Vec<Listed>,
    ) -> Result<(), StoreError> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if !valid_name(&name) {
                continue;
            }
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() && depth < 8 {
                let inner = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                self.walk(&path, &inner, depth + 1, out)?;
            } else if kind.is_file() {
                out.push(Listed {
                    id: self.id_of(&path),
                    folder: folder.to_string(),
                    info: self.info(&path)?,
                });
            }
        }
        Ok(())
    }
}
