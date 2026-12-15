//! Temporary files a request writes or reads, gone when dropped.

use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new(name: &str) -> Scratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let file = format!("speedrun-{}-{nanos}-{name}", std::process::id());
        Scratch(std::env::temp_dir().join(file))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }

    /// The file's text; empty when there is none.
    pub(super) fn text(&self) -> String {
        fs::read_to_string(&self.0).unwrap_or_default()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
