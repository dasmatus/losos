use alloc::format;

use super::*;
use crate::Ask;

#[test]
fn the_oldest_ended_jobs_go_and_live_ones_stay() {
    let ask = Ask::build()
        .image("alpine".into())
        .vcpu(1)
        .memory_mib(64)
        .max_seconds(60)
        .command(Vec::new())
        .done();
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
