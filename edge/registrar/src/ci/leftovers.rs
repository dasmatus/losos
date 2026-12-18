//! What a restart leaves in the queue's directory: archives and artifacts
//! of jobs nobody remembers any more.

use super::Ci;
use std::path::Path;

impl Ci {
    /// Delete every job archive and the artifact buffer under `dir`.
    pub(super) async fn clear_leftovers(dir: &Path) -> std::io::Result<()> {
        let mut entries = tokio::fs::read_dir(dir).await?;
        while let Some(e) = entries.next_entry().await? {
            if e.file_name().to_string_lossy().ends_with(".tar.gz") {
                let _ = tokio::fs::remove_file(e.path()).await;
            }
        }
        let _ = tokio::fs::remove_dir_all(dir.join("artifacts")).await;
        Ok(())
    }
}
