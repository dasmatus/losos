//! Following the owner's jobs: one look at each, every few seconds.

use std::path::PathBuf;
use std::time::Duration;

use losos_jobs::{Next, Record, Seen};

use super::{JobEngine, Store};
use crate::docker::{Account, Daemon};

/// The clock of the pass.
enum Every {
    Pass,
    /// How long a new job's service may take to appear.
    Appear,
}

impl Every {
    fn seconds(&self) -> u64 {
        match self {
            Self::Pass => 5,
            Self::Appear => 60,
        }
    }
}

/// The jobs of this box, over a Swarm and a store.
#[derive(Debug, Clone)]
pub struct Jobs<Any> {
    pub engine: Any,
    pub store: Store,
}

impl Jobs<Daemon> {
    /// The box's own: the daemon the Swarm runs on and lososd's folder.
    #[must_use]
    pub fn of_box() -> Self {
        let folder = std::env::var_os("LOSOS_STATE_DIR")
            .map_or_else(|| PathBuf::from("/var/lib/losos"), PathBuf::from);
        Self {
            engine: Daemon::of(Account::Mesh),
            store: Store::at(folder),
        }
    }

    /// Follow the jobs on a thread of their own for the life of the daemon.
    pub fn follow() {
        let spawned = std::thread::Builder::new()
            .name("lososd-jobs".into())
            .spawn(|| {
                let jobs = Self::of_box();
                loop {
                    if let Err(why) = jobs.pass(crate::login::now()) {
                        tracing::debug!("jobs: {why:#}");
                    }
                    std::thread::sleep(Duration::from_secs(Every::Pass.seconds()));
                }
            });
        if let Err(why) = spawned {
            tracing::error!(error = ?why, "could not start the jobs thread");
        }
    }
}

impl<Any: JobEngine> Jobs<Any> {
    /// One look at every live job, and the ended ones' services removed.
    ///
    /// # Errors
    /// Docker does not answer or the store refuses.
    pub fn pass(&self, now: u64) -> anyhow::Result<()> {
        let jobs = self.store.all()?;
        if jobs.is_empty() {
            return Ok(());
        }
        let names = self.engine.names()?;
        for job in jobs {
            let id = job.id.clone();
            if let Err(why) = self.look_at(job, names.contains(&id), now) {
                tracing::warn!("jobs: {id}: {why:#}");
            }
        }
        Ok(())
    }

    /// One look at one job, whose service is `there` or not.
    fn look_at(&self, mut job: Record, there: bool, now: u64) -> anyhow::Result<()> {
        if job.outcome.is_some() {
            // Docker was away when it ended; its service goes now.
            return if there {
                self.engine.remove(&job.id)
            } else {
                Ok(())
            };
        }
        let seen = if there {
            self.engine.look(&job.id)?
        } else if now < job.created_at + Every::Appear.seconds() {
            return Ok(());
        } else {
            Seen::lost()
        };
        let late = job.past_limit(now);
        if let Next::End(_) = job.look(&seen, now) {
            return self.finish(&job);
        }
        let kept = self.keep(&job);
        if kept.is_err() && late {
            self.engine.remove(&job.id)?;
        }
        kept
    }

    /// Keep an ended job's output and record, and remove its service. A full
    /// disk loses the first two for now, and never keeps a job running.
    pub(super) fn finish(&self, job: &Record) -> anyhow::Result<()> {
        let logs = self.engine.logs(&job.id);
        if let Err(why) = logs.and_then(|logs| self.store.keep_log(&job.id, &logs.text)) {
            tracing::warn!("jobs: the output of {} is lost: {why:#}", job.id);
        }
        let kept = self.keep(job);
        self.engine.remove(&job.id)?;
        kept
    }

    /// Write a record, unless the job has ended in the meantime.
    fn keep(&self, job: &Record) -> anyhow::Result<()> {
        self.store.change(|jobs| {
            if let Some(kept) = jobs.get_mut(&job.id) {
                if kept.outcome.is_none() {
                    *kept = job.clone();
                }
            }
            Ok(())
        })
    }
}
