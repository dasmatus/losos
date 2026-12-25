//! Reading and writing the people file.

use std::path::Path;

use losos_people_core::document::Document;

use super::People;
use crate::windows::Account;

impl People {
    pub(super) fn read(&self) -> anyhow::Result<Document> {
        let path = self.checked_path()?;
        match std::fs::read(&path) {
            Ok(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => Ok(Document::default()),
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Document::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", path.display())),
        }
    }

    pub(super) fn write(&self, doc: &Document) -> anyhow::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
        let path = self.checked_path()?;
        let dir = path.parent().unwrap_or(Path::new("/"));
        std::fs::create_dir_all(dir)?;
        if dir.exists() {
            let dir_meta = std::fs::metadata(dir)?;
            #[cfg(not(debug_assertions))]
            if dir_meta.uid() != 0 {
                anyhow::bail!(
                    "refusing to write people file: {} is not owned by root",
                    dir.display()
                );
            }
            #[cfg(debug_assertions)]
            let _ = dir_meta.uid();
        }
        let bytes = serde_json::to_vec_pretty(doc)?;
        {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&path)?;
            f.write_all(&bytes)?;
            f.write_all(b"\n")?;
            f.sync_all()?;
        }
        if let Some(group) = &self.group {
            let group = Self::checked_group(group)?;
            // chgrp through the system tool rather than a libc call: the
            // crate forbids unsafe code and the group is a validated name.
            let status = std::process::Command::new("chgrp")
                .arg("--")
                .arg(&group)
                .arg(&path)
                .status();
            if !status.is_ok_and(|s| s.success()) {
                tracing::warn!(group = %group, "could not hand the people file to LosOS Login's group");
            }
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640))?;
        }
        if let Some(windows) = &self.windows {
            windows.sync(&Account::everyone(doc))?;
        }
        Ok(())
    }
}
