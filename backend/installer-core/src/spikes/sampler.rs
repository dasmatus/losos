//! The watcher's work of one second, for memory and the processor.

use super::{Limits, Meter, Process, Resource, Seen, Stretch, Tracker};
use crate::output::ProcStat;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// Watches memory and the processor, a second at a time.
#[derive(Debug, Clone)]
pub struct Sampler {
    memory: Tracker,
    processor: Tracker,
    times: Option<(u64, u64)>,
    /// Each process's ticks a second ago, for its share since.
    ticks: BTreeMap<u32, u64>,
}

impl Sampler {
    /// Starts from `stat`, the text of `/proc/stat` now. Two stretches of
    /// one resource with the same `fingerprint` are one spike.
    #[must_use]
    pub fn new(limits: Limits, fingerprint: fn(&Stretch) -> String, stat: &str) -> Self {
        Self {
            memory: Tracker::new(Resource::Memory, limits.memory(), fingerprint),
            processor: Tracker::new(Resource::Processor, limits.processor(), fingerprint),
            times: ProcStat::cpu_times(stat),
            ticks: BTreeMap::new(),
        }
    }

    /// One second later, in `step`: `memory` in use in percent, `/proc/stat`
    /// again, and a way to list the processes, called only when one of the
    /// two is high.
    pub fn second(
        &mut self,
        step: &str,
        memory: u64,
        stat: &str,
        processes: impl FnOnce() -> Vec<Seen>,
    ) {
        let times = ProcStat::cpu_times(stat);
        let busy = Meter::processor(self.times, times);
        self.times = times;
        let seen = if self.memory.is_high(memory) || self.processor.is_high(busy) {
            processes()
        } else {
            Vec::new()
        };
        let by_memory = self
            .memory
            .wants_top(memory)
            .then(|| Process::top(&seen, &self.ticks, Resource::Memory));
        let by_processor = self
            .processor
            .wants_top(busy)
            .then(|| Process::top(&seen, &self.ticks, Resource::Processor));
        self.memory.sample(memory, step, by_memory);
        self.processor.sample(busy, step, by_processor);
        self.ticks = seen.iter().map(|seen| (seen.pid(), seen.ticks())).collect();
    }

    /// The spikes of memory, then the processor's.
    #[must_use]
    pub fn finish(self) -> Vec<Stretch> {
        let mut spikes = self.memory.finish();
        spikes.extend(self.processor.finish());
        spikes
    }
}

#[cfg(test)]
mod tests;
