use super::{Process, Seen};
use crate::spikes::Resource;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;

#[test]
fn the_biggest_come_first_and_only_eight_are_kept() {
    let now: Vec<Seen> = (0..10)
        .map(|pid| Seen {
            pid,
            name: format!("job{pid}"),
            ticks: 100 + u64::from(pid),
            pages: 2560 - 256 * u64::from(pid),
        })
        .collect();
    // Every process but the last was there a second ago, with 100 ticks.
    let before: BTreeMap<u32, u64> = (0..9).map(|pid| (pid, 100)).collect();

    let memory = Process::top(&now, &before, Resource::Memory);
    assert_eq!(memory.len(), 8);
    assert_eq!((memory[0].name.as_str(), memory[0].rss_mib), ("job0", 10));

    let processor = Process::top(&now, &before, Resource::Processor);
    assert_eq!(processor.len(), 8);
    let first = &processor[0];
    assert_eq!((first.name.as_str(), first.cpu_percent), ("job8", 8));
    assert!(!processor.iter().any(|process| process.name == "job9"));
}
