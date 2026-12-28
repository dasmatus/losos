//! One resource's use over time, cut into spikes.

use super::{Process, Resource, Threshold};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// A stretch of time when use stayed at or over the threshold.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(peak, threshold, seconds, step, top, samples),
    copy(resource),
    build
)]
pub struct Stretch {
    resource: Resource,
    /// The highest use seen, in percent of the machine's.
    peak: u64,
    /// The threshold it crossed, in percent.
    threshold: u64,
    /// How long it stayed over, in seconds.
    seconds: u64,
    /// The install's step at the peak.
    step: String,
    /// The biggest processes at the peak, the biggest first.
    top: Vec<Process>,
    /// Use once a second while it lasted, in percent, for ten minutes.
    samples: Vec<u64>,
}

/// One resource's use, a sample a second, cut into spikes.
#[derive(Debug, Clone)]
pub struct Tracker {
    resource: Resource,
    threshold: Threshold,
    fingerprint: fn(&Stretch) -> String,
    open: Option<Stretch>,
    done: Vec<Stretch>,
}

impl Tracker {
    /// Watches `resource`. Two stretches with the same `fingerprint` are
    /// one spike.
    #[must_use]
    pub fn new(
        resource: Resource,
        threshold: Threshold,
        fingerprint: fn(&Stretch) -> String,
    ) -> Self {
        Self {
            resource,
            threshold,
            fingerprint,
            open: None,
            done: Vec::new(),
        }
    }

    /// Whether `percent` is at or over the threshold.
    #[must_use]
    pub fn is_high(&self, percent: u64) -> bool {
        percent >= self.threshold.percent()
    }

    /// Whether the next sample at `percent` would be the peak so far, so
    /// the caller reads the processes for it.
    #[must_use]
    pub fn wants_top(&self, percent: u64) -> bool {
        self.is_high(percent) && self.open.as_ref().is_none_or(|open| percent > open.peak)
    }

    /// One second's use, the step it was in, and the processes at that
    /// second when [`Tracker::wants_top`] asked for them.
    pub fn sample(&mut self, percent: u64, step: &str, top: Option<Vec<Process>>) {
        if !self.is_high(percent) {
            self.close();
            return;
        }
        let (resource, threshold) = (self.resource, self.threshold.percent());
        let spike = self.open.get_or_insert_with(|| Stretch {
            resource,
            peak: 0,
            threshold,
            seconds: 0,
            step: step.to_owned(),
            top: Vec::new(),
            samples: Vec::new(),
        });
        spike.seconds += 1;
        // Ten minutes, once a second.
        if spike.samples.len() < 600 {
            spike.samples.push(percent);
        }
        if spike.step.is_empty() && !step.is_empty() {
            step.clone_into(&mut spike.step);
        }
        if percent > spike.peak {
            spike.peak = percent;
            if !step.is_empty() {
                step.clone_into(&mut spike.step);
            }
            if let Some(top) = top {
                spike.top = top;
            }
        }
    }

    fn close(&mut self) {
        let Some(spike) = self.open.take() else {
            return;
        };
        if spike.seconds < self.threshold.secs() {
            return;
        }
        // The same resource in the same step is one spike: the highest
        // peak with what was running then, and the longest stretch.
        let fingerprint = self.fingerprint;
        let same = fingerprint(&spike);
        match self.done.iter_mut().find(|kept| fingerprint(kept) == same) {
            Some(kept) => {
                let seconds = kept.seconds.max(spike.seconds);
                if spike.peak > kept.peak {
                    *kept = spike;
                }
                kept.seconds = seconds;
            }
            None => self.done.push(spike),
        }
    }

    /// The spikes, the one still running included.
    #[must_use]
    pub fn finish(mut self) -> Vec<Stretch> {
        self.close();
        self.done
    }
}

#[cfg(test)]
mod tests;
