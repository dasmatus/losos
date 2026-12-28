use super::Sampler;
use crate::spikes::{Limits, Resource, Seen};
use alloc::string::ToString;
use alloc::vec;

#[test]
fn processes_are_listed_only_while_use_is_high() {
    let limits = Limits::from_settings(|_| Some("1".to_string()));
    let mut sampler = Sampler::new(limits, |stretch| stretch.step().clone(), "cpu 0 0 0 0\n");
    // Nothing busy and no memory used: the list is not asked for.
    sampler.second("Copying", 0, "cpu 0 0 0 100\n", || {
        panic!("the processes were listed")
    });
    for (stat, ticks) in [("cpu 50 0 0 150\n", 10), ("cpu 140 0 0 160\n", 60)] {
        let nix = Seen::build()
            .pid(7)
            .name("nix".to_string())
            .ticks(ticks)
            .pages(512)
            .done();
        sampler.second("Copying", 30, stat, || vec![nix]);
    }
    let spikes = sampler.finish();
    assert_eq!(spikes.len(), 2);
    assert_eq!(spikes[0].resource(), Resource::Memory);
    assert_eq!((spikes[0].peak(), spikes[0].seconds()), (30, 2));
    assert_eq!(spikes[0].top()[0].rss_mib(), 2);
    assert_eq!(spikes[1].resource(), Resource::Processor);
    assert_eq!(*spikes[1].samples(), vec![50, 90]);
    assert_eq!(spikes[1].top()[0].cpu_percent(), 50);
}
