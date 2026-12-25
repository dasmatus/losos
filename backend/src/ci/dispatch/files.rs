//! The dispatcher's files: each job's log and each run's commit archive.

use super::{Cap, Ci};
use crate::ci::db::Run;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

impl Ci {
    pub fn log_path(&self, job: i64) -> PathBuf {
        self.dir.join("logs").join(format!("{job}.log"))
    }

    pub(super) fn archive_path(&self, run: &Run) -> PathBuf {
        self.dir.join("archives").join(format!("{}.tar.gz", run.id))
    }

    /// Keep the commit's files for the jobs of the run `id`.
    pub(super) fn save_archive(&self, id: i64, archive: &[u8]) -> anyhow::Result<()> {
        let _ = std::fs::create_dir_all(self.dir.join("archives"));
        if let Some(run) = self.store.run(id)? {
            std::fs::write(self.archive_path(&run), archive)?;
        }
        Ok(())
    }

    /// Add to a job's log, up to [`Cap::LogBytes`].
    pub fn append_log(&self, job: i64, text: &str) {
        if text.is_empty() {
            return;
        }
        let path = self.log_path(job);
        let have = std::fs::metadata(&path).map_or(0, |meta| meta.len());
        let Some((piece, cut)) = Cap::log_piece(have, text.as_bytes()) else {
            return;
        };
        let _ = std::fs::create_dir_all(self.dir.join("logs"));
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = file.write_all(piece);
            if cut {
                let _ = file.write_all(Cap::cut_note().as_bytes());
            }
        }
    }

    /// A job's log from byte `from`.
    pub fn read_log(&self, job: i64, from: u64) -> String {
        let Ok(mut file) = std::fs::File::open(self.log_path(job)) else {
            return String::new();
        };
        let _ = file.seek(SeekFrom::Start(from));
        let mut text = Vec::new();
        let _ = file.read_to_end(&mut text);
        String::from_utf8_lossy(&text).into_owned()
    }
}
