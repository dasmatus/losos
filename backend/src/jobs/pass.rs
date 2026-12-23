//! Starting, following and stopping the owner's jobs.

use std::path::PathBuf;
use std::time::Duration;

use losos_jobs::{Ask, Next, Record, Refusal, Rules, Seen};

use super::{JobBox, JobEngine, Store};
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

/// Why a job was not started, for the person who asked.
#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error(transparent)]
    Refused(#[from] Refusal),
    #[error("this box manages no Swarm; run the job from one of the Swarm's managers")]
    NoSwarm,
    #[error("no box of the Swarm has that name")]
    NoSuchBox,
    #[error("no such job")]
    NoSuchJob,
    #[error(transparent)]
    Failed(#[from] anyhow::Error),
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
    /// Start a job of `owner`'s on the box `node`.
    ///
    /// # Errors
    /// The request is out of bounds, the Swarm has no such box, or Docker or
    /// the store refuses.
    pub fn start(&self, owner: &str, node: &str, ask: Ask, now: u64) -> Result<Record, JobError> {
        // Whoever may start one owns the box, so any image will do.
        let rules = Rules {
            images: vec![ask.image.clone()],
            memory_mib_per_vcpu: None,
        };
        ask.check(&rules)?;
        let boxes = self.engine.boxes()?.ok_or(JobError::NoSwarm)?;
        if !boxes.iter().any(|one: &JobBox| one.node == node) {
            return Err(JobError::NoSuchBox);
        }
        let id = format!("job-{}", crate::tag::queue::new_id());
        let job = Record::new(id, owner.into(), node.into(), ask, now);
        self.store.change(|jobs| {
            jobs.insert(job.id.clone(), job.clone());
            Ok(())
        })?;
        if let Err(why) = self.engine.start(&job) {
            self.store.change(|jobs| Ok(jobs.remove(&job.id)))?;
            return Err(why.into());
        }
        Ok(job)
    }

    /// Stop a job; one that has ended stays as it ended.
    ///
    /// # Errors
    /// There is no such job, or Docker or the store refuses.
    pub fn stop(&self, id: &str, now: u64) -> Result<Record, JobError> {
        let mut job = self.find(id)?;
        if job.stop(now) {
            self.finish(&job)?;
        }
        Ok(job)
    }

    /// A job with what it wrote so far.
    ///
    /// # Errors
    /// There is no such job, or Docker does not answer for a live one.
    pub fn logs(&self, id: &str) -> Result<(Record, String), JobError> {
        let job = self.find(id)?;
        let text = if job.outcome.is_some() {
            self.store.log_of(id)
        } else {
            self.engine.logs(id)?.text
        };
        Ok((job, text))
    }

    fn find(&self, id: &str) -> Result<Record, JobError> {
        let jobs = self.store.all()?;
        jobs.into_iter()
            .find(|job| job.id == id)
            .ok_or(JobError::NoSuchJob)
    }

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
        for mut job in jobs {
            if job.outcome.is_some() {
                // Docker was away when it ended; its service goes now.
                if names.contains(&job.id) {
                    self.engine.remove(&job.id)?;
                }
                continue;
            }
            let seen = if names.contains(&job.id) {
                self.engine.look(&job.id)?
            } else if now < job.created_at + Every::Appear.seconds() {
                continue;
            } else {
                Seen::lost()
            };
            match job.look(&seen, now) {
                Next::Wait => self.keep(&job)?,
                Next::End(_) => self.finish(&job)?,
            }
        }
        Ok(())
    }

    /// Keep an ended job's output and record, then remove its service.
    fn finish(&self, job: &Record) -> anyhow::Result<()> {
        match self.engine.logs(&job.id) {
            Ok(logs) => self.store.keep_log(&job.id, &logs.text)?,
            Err(why) => tracing::warn!("jobs: the output of {} is lost: {why:#}", job.id),
        }
        self.keep(job)?;
        self.engine.remove(&job.id)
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
