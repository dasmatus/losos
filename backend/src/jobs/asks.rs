//! What a person asks of the jobs: start one, stop one, read what it wrote.

use losos_jobs::{Ask, Record, Refusal, Rules};

use super::{JobBox, JobEngine, Jobs};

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
        let id = format!("job-{}", crate::tag::queue::Fresh::id());
        let job = Record::new(id, owner.into(), node.into(), ask, now);
        self.store.change(|jobs| {
            jobs.insert(job.id.clone(), job.clone());
            Ok(())
        })?;
        let Err(why) = self.engine.start(&job) else {
            return Ok(job);
        };
        // Docker may have taken it and only its answer got lost. While it
        // cannot say, the record stays and the pass finds out.
        match self.engine.names() {
            Ok(names) if names.contains(&job.id) => return Ok(job),
            Ok(_) => drop(self.store.change(|jobs| Ok(jobs.remove(&job.id)))?),
            Err(away) => tracing::warn!("jobs: did {} start? {away:#}", job.id),
        }
        Err(why.into())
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
}
