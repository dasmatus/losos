//! The output of ended jobs, one file each beside the ledger.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::fsutil::atomic_write;

/// The folder the files are in.
pub(super) struct Shelf {
    folder: PathBuf,
}

impl Shelf {
    pub(super) fn beside(ledger: &str) -> Self {
        Self {
            folder: Path::new(ledger).with_file_name("job-logs"),
        }
    }

    /// The file of the job `id`, which this edge made up itself.
    fn file(&self, id: &str) -> PathBuf {
        self.folder.join(format!("{id}.log"))
    }

    /// Keep `text`. An empty one is not written: a second try, after the
    /// service is gone, reads nothing and must not erase the first.
    pub(super) async fn keep(&self, id: &str, text: &str) -> std::io::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        tokio::fs::create_dir_all(&self.folder).await?;
        atomic_write(&self.file(id), text.as_bytes(), 0o600).await
    }

    /// What was kept, or nothing.
    pub(super) async fn read(&self, id: &str) -> String {
        tokio::fs::read_to_string(self.file(id))
            .await
            .unwrap_or_default()
    }

    pub(super) async fn drop(&self, id: &str) -> std::io::Result<()> {
        match tokio::fs::remove_file(self.file(id)).await {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
            _ => Ok(()),
        }
    }
}
