//! How long a source of wrong tries has to wait.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use core::ops::{Add, Sub};
use core::time::Duration;

/// The limits.
enum Limit {
    /// Wrong tries before a source is delayed. Generous enough that an owner
    /// fumbling a pasted token is never slowed.
    Free = 10,
    /// The longest delay in seconds, so a typo storm is never a lockout
    /// measured in hours.
    Delay = 300,
    /// Sources kept. Someone on the LAN can spoof addresses, so the map must
    /// not grow without bound; past this, the oldest are dropped.
    Tracked = 1024,
    /// Seconds after which a quiet source is forgotten.
    Forgotten = 3600,
}

#[derive(Debug)]
struct Record<Moment> {
    failures: u64,
    last: Moment,
}

/// How long a caller has to wait, as a header says it.
#[derive(Debug, Clone, Copy)]
pub struct Wait;

impl Wait {
    /// Whole seconds for a `Retry-After` header, rounded up and at least 1.
    #[must_use]
    pub fn secs(wait: Duration) -> u64 {
        (wait.as_secs() + u64::from(wait.subsec_nanos() > 0)).max(1)
    }
}

/// Wrong tries by source, each with an exponential delay once the free ones
/// are spent. `Moment` is the caller's clock.
#[derive(Debug)]
pub struct Attempts<Moment> {
    sources: BTreeMap<String, Record<Moment>>,
}

impl<Moment> Default for Attempts<Moment> {
    fn default() -> Self {
        Self {
            sources: BTreeMap::new(),
        }
    }
}

impl<Moment> Attempts<Moment>
where
    Moment: Copy + Ord + Add<Duration, Output = Moment> + Sub<Output = Duration>,
{
    /// Whether `source` may try now.
    // A blocked attempt is refused even with the right token, or the delay
    // would only slow guesses that were already wrong. It is not counted, so
    // hammering cannot push the window out.
    ///
    /// # Errors
    /// How long it still has to wait.
    pub fn check(&self, source: &str, now: Moment) -> Result<(), Duration> {
        let Some(record) = self.sources.get(source) else {
            return Ok(());
        };
        let until = record.last + Self::delay(record.failures);
        if now < until {
            Err(until - now)
        } else {
            Ok(())
        }
    }

    /// Count a wrong try of `source`.
    pub fn fail(&mut self, source: &str, now: Moment) {
        if self.is_full() && !self.sources.contains_key(source) {
            self.make_room(now);
        }
        let record = self.sources.entry(source.to_string()).or_insert(Record {
            failures: 0,
            last: now,
        });
        record.failures = record.failures.saturating_add(1);
        record.last = now;
    }

    /// A right answer clears what `source` got wrong: no permanent lockout.
    pub fn succeed(&mut self, source: &str) {
        self.sources.remove(source);
    }

    /// How many sources are kept.
    #[must_use]
    pub fn tracked(&self) -> usize {
        self.sources.len()
    }

    fn is_full(&self) -> bool {
        self.sources.len() >= Limit::Tracked as usize
    }

    /// Forget the quiet sources, or the oldest one when none is quiet.
    fn make_room(&mut self, now: Moment) {
        let forgotten = Duration::from_secs(Limit::Forgotten as u64);
        self.sources
            .retain(|_, record| now < record.last + forgotten);
        if !self.is_full() {
            return;
        }
        let oldest = self
            .sources
            .iter()
            .min_by_key(|(_, record)| record.last)
            .map(|(source, _)| source.clone());
        if let Some(oldest) = oldest {
            self.sources.remove(&oldest);
        }
    }

    fn delay(failures: u64) -> Duration {
        let Some(over) = failures.checked_sub(Limit::Free as u64 + 1) else {
            return Duration::ZERO;
        };
        Duration::from_secs((1u64 << over.min(16)).min(Limit::Delay as u64))
    }
}
