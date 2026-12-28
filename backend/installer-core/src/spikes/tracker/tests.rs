use super::{Stretch, Tracker};
use crate::spikes::{Process, Resource, Threshold};
use alloc::vec;

fn tracker(resource: Resource, percent: u64, secs: u64) -> Tracker {
    Tracker::new(resource, Threshold::new(percent, secs), |stretch| {
        stretch.step.clone()
    })
}

#[test]
fn a_short_high_is_no_spike_and_a_long_one_keeps_its_peak() {
    let mut memory = tracker(Resource::Memory, 90, 3);
    for percent in [95, 96, 50] {
        memory.sample(percent, "Downloading", None);
    }
    assert_eq!(memory.clone().finish(), [] as [Stretch; 0]);
    let nix = Process::build()
        .name("nix".into())
        .rss_mib(3000)
        .cpu_percent(100)
        .done();
    for percent in [91, 97, 93, 92, 10] {
        let top = memory.wants_top(percent).then(|| vec![nix.clone()]);
        memory.sample(percent, "Installing the system", top);
    }
    let spikes = memory.finish();
    assert_eq!(spikes.len(), 1);
    assert_eq!(spikes[0].peak, 97);
    assert_eq!(spikes[0].seconds, 4);
    assert_eq!(spikes[0].samples, vec![91, 97, 93, 92]);
    assert_eq!(spikes[0].top, vec![nix]);
    assert_eq!(spikes[0].step, "Installing the system");
}

#[test]
fn the_same_step_twice_is_one_spike_and_one_still_running_counts() {
    let mut processor = tracker(Resource::Processor, 50, 1);
    for percent in [60, 10, 80, 10, 70, 70] {
        processor.sample(percent, "Unpacking", None);
    }
    let spikes = processor.finish();
    assert_eq!(spikes.len(), 1);
    assert_eq!(spikes[0].peak, 80);
    assert_eq!(spikes[0].seconds, 2);
}

#[test]
fn another_step_is_another_spike() {
    let mut processor = tracker(Resource::Processor, 50, 1);
    processor.sample(60, "Unpacking", None);
    processor.sample(10, "Unpacking", None);
    processor.sample(70, "Copying", None);
    assert_eq!(processor.finish().len(), 2);
}

#[test]
fn a_long_spike_keeps_ten_minutes_of_samples() {
    let mut processor = tracker(Resource::Processor, 50, 1);
    for _ in 0..700 {
        processor.sample(60, "Unpacking", None);
    }
    let spikes = processor.finish();
    assert_eq!((spikes[0].seconds, spikes[0].samples.len()), (700, 600));
}
