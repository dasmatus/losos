//! How many ended jobs are remembered.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Record;

/// The jobs a box started, by id.
pub struct History;

impl History {
    /// How many ended jobs stay.
    fn most() -> usize {
        50
    }

    /// Drop all but the newest ended jobs. Gives the ids of the dropped
    /// ones, oldest first, whose output can go too.
    pub fn trim(jobs: &mut BTreeMap<String, Record>) -> Vec<String> {
        let mut ended: Vec<(u64, String)> = jobs
            .values()
            .filter_map(|job| Some((job.ended_at()?, job.id().clone())))
            .collect();
        ended.sort_unstable();
        ended.truncate(ended.len().saturating_sub(Self::most()));
        ended
            .into_iter()
            .map(|(_, id)| id)
            .inspect(|id| drop(jobs.remove(id)))
            .collect()
    }
}

#[cfg(test)]
mod tests;
