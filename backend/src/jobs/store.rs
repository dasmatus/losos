//! The jobs this box started, in lososd's state folder, and what the ended
//! ones wrote.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::PathBuf;

use losos_jobs::Record;

use crate::io_backend::atomic_write_secret;

/// How much is kept.
enum Keep {
    Ended,
}

impl Keep {
    fn most(&self) -> usize {
        match self {
            Self::Ended => 50,
        }
    }
}

/// `jobs.json` and `job-logs/` in one folder.
#[derive(Debug, Clone)]
pub struct Store {
    folder: PathBuf,
}

impl Store {
    #[must_use]
    pub fn at(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("jobs.json")
    }

    fn log(&self, id: &str) -> PathBuf {
        self.folder.join("job-logs").join(format!("{id}.log"))
    }

    /// Every job, newest first.
    ///
    /// # Errors
    /// The file is there and cannot be read.
    pub fn all(&self) -> anyhow::Result<Vec<Record>> {
        let mut jobs: Vec<Record> = self.read()?.into_values().collect();
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_at));
        Ok(jobs)
    }

    fn read(&self) -> anyhow::Result<BTreeMap<String, Record>> {
        match std::fs::read(self.file()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(why) => Err(why.into()),
        }
    }

    /// Change the jobs in one write, one caller at a time: the pass and a
    /// request can want to at once. Nothing is written when nothing changed.
    ///
    /// # Errors
    /// The file cannot be read or written, or `change` fails.
    pub fn change<Said>(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, Record>) -> anyhow::Result<Said>,
    ) -> anyhow::Result<Said> {
        std::fs::create_dir_all(&self.folder)?;
        let lock = File::create(self.folder.join("jobs.lock"))?;
        lock.lock()?;
        let before = self.read()?;
        let mut jobs = before.clone();
        let said = change(&mut jobs)?;
        self.forget(&mut jobs);
        if jobs != before {
            atomic_write_secret(&self.file(), &serde_json::to_vec_pretty(&jobs)?)?;
        }
        Ok(said)
    }

    /// Drop all but the newest ended jobs, with what they wrote.
    fn forget(&self, jobs: &mut BTreeMap<String, Record>) {
        let mut ended: Vec<(u64, String)> = jobs
            .values()
            .filter_map(|job| Some((job.ended_at?, job.id.clone())))
            .collect();
        ended.sort_unstable();
        let extra = ended.len().saturating_sub(Keep::Ended.most());
        for (_, id) in ended.into_iter().take(extra) {
            jobs.remove(&id);
            if let Err(why) = std::fs::remove_file(self.log(&id)) {
                tracing::debug!("jobs: no log of {id} to drop: {why}");
            }
        }
    }

    /// Keep what an ended job wrote. An empty text is not written: a second
    /// try, after the service is gone, must not erase the first.
    ///
    /// # Errors
    /// The file cannot be written.
    pub fn keep_log(&self, id: &str, text: &str) -> anyhow::Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        atomic_write_secret(&self.log(id), text.as_bytes())
    }

    /// What was kept of a job's output, or nothing.
    #[must_use]
    pub fn log_of(&self, id: &str) -> String {
        std::fs::read_to_string(self.log(id)).unwrap_or_default()
    }
}
