//! What the registry said, remembered; and how many may ask it at once.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use ghcr_cache_core::{Artifact, Config, Counter, Counters, Index, Minutes};
use tokio::sync::Semaphore;

use crate::{
    registry::{NarSource, Registry, Unavailable},
    turns::Turns,
    upstream::Upstream,
};

/// What the registry holds for a hash: an artifact, or nothing.
type Published = Option<Arc<Artifact>>;

/// Nothing could be said about a path: Nix should ask again later.
pub(crate) struct AskAgain;

/// The settings, the registry behind them and everything remembered.
pub struct Cache {
    config: Config,
    registry: Registry,
    upstream: Upstream,
    index: Mutex<Index<Published>>,
    addresses: Mutex<Index<String>>,
    turns: Turns,
    lookups: Semaphore,
    counters: Counters,
    minutes: Mutex<Minutes>,
    started: Instant,
}

impl Cache {
    /// A cache with nothing remembered yet.
    ///
    /// # Errors
    /// Returns the HTTP client's error when it cannot be set up.
    pub fn new(config: Config) -> reqwest::Result<Cache> {
        Ok(Cache {
            registry: Registry::new(&config)?,
            upstream: Upstream::new(&config)?,
            index: Mutex::new(Index::new(20_000)),
            addresses: Mutex::new(Index::new(2_000)),
            turns: Turns::new(1024),
            lookups: Semaphore::new(config.max_lookups()),
            counters: Counters::new(),
            minutes: Mutex::new(Minutes::new()),
            started: Instant::now(),
            config,
        })
    }

    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    pub(crate) fn count(&self, counter: Counter) {
        self.counters.add(counter);
        if counter.is_about_a_path() {
            self.minutes().add(self.now(), counter.is_failure());
        }
    }

    /// Counts a path that is not published here: a miss, unless
    /// cache.nixos.org has it.
    pub(crate) async fn count_absent(&self, hash: &str) {
        let held = self.upstream.holds(&self.config, hash, self.now()).await;
        self.count(if held {
            Counter::NarInfoUpstream
        } else {
            Counter::NarInfoMiss
        });
    }

    pub(crate) fn stats_json(&self) -> String {
        let now = self.now();
        let published = self.index().count(Option::is_some);
        let minutes = self.minutes().json(now);
        self.counters
            .json(now, published, self.config.repository(), &minutes)
    }

    fn minutes(&self) -> MutexGuard<'_, Minutes> {
        self.minutes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The artifact for `hash`, or None when it is not published.
    pub(crate) async fn artifact(&self, hash: &str) -> Result<Published, AskAgain> {
        if let Some(known) = self.index().find(hash, self.now()) {
            return Ok(known);
        }
        let waiting = Duration::from_secs(self.config.registry_timeout_secs() * 2);
        let turn = async { (self.turns.take(hash).await, self.lookups.acquire().await) };
        let Ok((_turn, Ok(_slot))) = tokio::time::timeout(waiting, turn).await else {
            self.count(Counter::LookupRefused);
            return Err(AskAgain);
        };
        if let Some(known) = self.index().find(hash, self.now()) {
            return Ok(known);
        }
        let answer = self.registry.artifact(hash).await;
        let published = self.checked(hash, answer)?.map(Arc::new);
        let keep = if published.is_some() {
            6 * 60 * 60
        } else {
            self.config.absent_secs()
        };
        let now = self.now();
        self.index()
            .remember(hash, published.clone(), now, now + keep);
        Ok(published)
    }

    /// The bytes of a published NAR. An address in the registry's storage
    /// is good for minutes, so the jobs of one CI run share it.
    pub(crate) async fn nar(&self, hash: &str, nar: &Artifact) -> Result<NarSource, AskAgain> {
        let redirect = self.config.redirect_nars();
        let _turn = if redirect {
            Some(self.turns.take(hash).await)
        } else {
            None
        };
        if let Some(address) = self.addresses().find(hash, self.now()) {
            return Ok(NarSource::Storage(address));
        }
        let answer = self.registry.nar(nar.nar_digest(), redirect).await;
        let source = self.checked(hash, answer)?;
        match &source {
            NarSource::Storage(address) => {
                let now = self.now();
                self.addresses()
                    .remember(hash, address.clone(), now, now + 120);
            }
            NarSource::Stream(_) => {}
            NarSource::Gone => self.index().forget(hash),
        }
        Ok(source)
    }

    fn checked<Answer>(
        &self,
        hash: &str,
        answer: Result<Answer, Unavailable>,
    ) -> Result<Answer, AskAgain> {
        match answer {
            Ok(found) => {
                self.count(Counter::LookupOk);
                Ok(found)
            }
            Err(error) => {
                self.count(Counter::LookupFail);
                eprintln!("losos-ghcr-cache: {hash}: {}", error.reason());
                Err(AskAgain)
            }
        }
    }

    /// Seconds since the start: a clock nobody can set back.
    fn now(&self) -> u64 {
        self.started.elapsed().as_secs()
    }

    fn addresses(&self) -> MutexGuard<'_, Index<String>> {
        self.addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn index(&self) -> MutexGuard<'_, Index<Published>> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
