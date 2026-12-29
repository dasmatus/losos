//! Dropping staged artifacts past their keeping time, when one is set.

use std::{fs, path::Path, time::SystemTime};

use crate::cache::Cache;

impl Cache {
    /// Removes narinfos and NAR directories older than the keeping time.
    pub(crate) fn sweep(&self) {
        if self.config().keep_seconds() <= 0 {
            return;
        }
        let root = self.root_path();
        if !root.is_dir() {
            return;
        }
        let now_secs = Self::now_secs();
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && Self::has_narinfo_suffix(&path)
                    && self.is_stale(&path, now_secs)
                {
                    let _removed = fs::remove_file(&path);
                }
            }
        }
        let nar_root = root.join("nar");
        if let Ok(entries) = fs::read_dir(&nar_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && self.is_stale(&path, now_secs) {
                    let _removed = fs::remove_dir_all(&path);
                }
            }
        }
    }

    fn is_stale(&self, path: &Path, now_secs: u64) -> bool {
        Self::modified_secs(path).is_some_and(|modified| self.config().is_stale(modified, now_secs))
    }

    fn has_narinfo_suffix(path: &Path) -> bool {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .ends_with(".narinfo")
    }

    fn modified_secs(path: &Path) -> Option<u64> {
        let modified = fs::metadata(path).ok()?.modified().ok()?;
        modified
            .duration_since(SystemTime::UNIX_EPOCH)
            .ok()
            .map(|elapsed| elapsed.as_secs())
    }
}
