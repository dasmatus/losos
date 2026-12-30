//! What the proxy answered since it started.

use alloc::{
    format,
    string::{String, ToString},
};
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

/// One thing that is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    CacheInfo,
    NarInfoHit,
    NarInfoMiss,
    NarInfoError,
    /// Not here, and cache.nixos.org has it: Nix takes it from there.
    NarInfoUpstream,
    NarHit,
    NarMiss,
    NarError,
    NotFound,
    LookupOk,
    LookupFail,
    LookupRefused,
}

impl Counter {
    /// The counters in the order of their slots, with their JSON names.
    /// The lookup names are the ones `/stats.json` has always used.
    fn all() -> [(Counter, &'static str); 12] {
        [
            (Counter::CacheInfo, "cache_info"),
            (Counter::NarInfoHit, "narinfo_hit"),
            (Counter::NarInfoMiss, "narinfo_miss"),
            (Counter::NarInfoError, "narinfo_error"),
            (Counter::NarInfoUpstream, "narinfo_upstream"),
            (Counter::NarHit, "nar_hit"),
            (Counter::NarMiss, "nar_miss"),
            (Counter::NarError, "nar_error"),
            (Counter::NotFound, "not_found"),
            (Counter::LookupOk, "pull_ok"),
            (Counter::LookupFail, "pull_fail"),
            (Counter::LookupRefused, "pull_refused"),
        ]
    }

    /// Whether the chart of the last hour shows it: what Nix asked about
    /// paths, and not the health check's steady `nix-cache-info`.
    #[must_use]
    pub fn is_about_a_path(self) -> bool {
        self.is_request() && !matches!(self, Counter::CacheInfo | Counter::NotFound)
    }

    /// Whether Nix was asked to come back because the registry was silent.
    #[must_use]
    pub fn is_failure(self) -> bool {
        matches!(self, Counter::NarInfoError | Counter::NarError)
    }

    /// Lookups go to the registry; the rest are requests from Nix.
    fn is_request(self) -> bool {
        !matches!(
            self,
            Counter::LookupOk | Counter::LookupFail | Counter::LookupRefused
        )
    }
}

/// The running totals.
#[derive(Debug, Default)]
pub struct Counters {
    slots: [AtomicU64; 12],
}

impl Counters {
    #[must_use]
    pub fn new() -> Counters {
        Counters::default()
    }

    pub fn add(&self, counter: Counter) {
        self.slots[counter as usize].fetch_add(1, Ordering::Relaxed);
    }

    #[must_use]
    pub fn get(&self, counter: Counter) -> u64 {
        self.slots[counter as usize].load(Ordering::Relaxed)
    }

    /// `/stats.json`: the totals, the repository and the last hour.
    #[must_use]
    pub fn json(
        &self,
        uptime_secs: u64,
        remembered: usize,
        repository: &str,
        minutes: &str,
    ) -> String {
        let total: u64 = Counter::all()
            .into_iter()
            .filter(|(counter, _name)| counter.is_request())
            .map(|(counter, _name)| self.get(counter))
            .sum();
        let mut json =
            format!("{{\"uptime\":{uptime_secs},\"cached\":{remembered},\"total\":{total}");
        for (counter, name) in Counter::all() {
            json.extend([",\"", name, "\":", &self.get(counter).to_string()]);
        }
        let repository = serde_json::Value::from(repository);
        let _ = write!(json, ",\"repository\":{repository},\"minutes\":{minutes}}}");
        json
    }
}
