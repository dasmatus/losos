//! Room in the queue. Finished jobs take a place too until they are
//! forgotten, so a box that sends many makes room out of its own.

use std::collections::HashMap;

use super::{Ci, CiError, Job, MAX_JOBS, MAX_OPEN_PER_BOX};

/// The bounds one box's jobs are kept to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum QueueLimit {
    /// Jobs of one box the edge keeps, finished ones included.
    KeptPerBox = 256,
}

impl Ci {
    /// Make a place for one more job of `origin`, or say why there is none.
    pub(super) fn make_room(
        &self,
        jobs: &mut HashMap<String, Job>,
        origin: &str,
    ) -> Result<(), CiError> {
        let own = jobs.values().filter(|job| job.origin == origin);
        let (kept, open) = own.fold((0, 0), |(kept, open), job| {
            (kept + 1, open + usize::from(!job.state.finished()))
        });
        if open >= MAX_OPEN_PER_BOX {
            return Err(CiError::Full(
                "this box has 64 jobs waiting or running already",
            ));
        }
        if kept >= QueueLimit::KeptPerBox as usize {
            self.forget_oldest(jobs, origin);
        }
        if jobs.len() >= MAX_JOBS {
            let Some(most) = Self::most_finished(jobs) else {
                return Err(CiError::Full(
                    "the edge holds as many jobs as it can; try again later",
                ));
            };
            self.forget_oldest(jobs, &most);
        }
        Ok(())
    }

    /// The box with the most finished jobs, if any job is finished.
    fn most_finished(jobs: &HashMap<String, Job>) -> Option<String> {
        let mut finished: HashMap<&str, usize> = HashMap::new();
        for job in jobs.values().filter(|job| job.state.finished()) {
            *finished.entry(job.origin.as_str()).or_default() += 1;
        }
        finished
            .into_iter()
            .max_by_key(|&(origin, count)| (count, origin))
            .map(|(origin, _)| origin.to_string())
    }

    /// Forget the job of `origin` that finished longest ago.
    fn forget_oldest(&self, jobs: &mut HashMap<String, Job>, origin: &str) {
        let oldest = jobs
            .iter()
            .filter(|(_, job)| job.origin == origin && job.state.finished())
            .min_by_key(|(id, job)| (job.touched, id.as_str()))
            .map(|(id, _)| id.clone());
        if let Some(id) = oldest {
            self.forget(jobs, &id);
        }
    }
}

#[cfg(test)]
mod tests;
