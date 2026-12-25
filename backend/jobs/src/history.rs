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
            .filter_map(|job| Some((job.ended_at?, job.id.clone())))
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
mod tests {
    use alloc::format;

    use super::*;
    use crate::Ask;

    #[test]
    fn the_oldest_ended_jobs_go_and_live_ones_stay() {
        let ask = Ask {
            image: "alpine".into(),
            vcpu: 1,
            memory_mib: 64,
            max_seconds: 60,
            command: Vec::new(),
        };
        let mut jobs = BTreeMap::new();
        for number in 0..53 {
            let id = format!("job-{number:02}");
            let mut job = Record::new(id.clone(), "ada".into(), "loft".into(), ask.clone(), 0);
            if number > 0 {
                job.stop(100 - number);
            }
            jobs.insert(id, job);
        }
        assert_eq!(History::trim(&mut jobs), ["job-52", "job-51"]);
        assert_eq!(jobs.len(), 51);
        assert!(jobs.contains_key("job-00"));
        assert_eq!(History::trim(&mut jobs), [""; 0]);
    }
}
