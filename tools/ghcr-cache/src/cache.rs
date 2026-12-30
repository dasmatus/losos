//! What the registry said, remembered; and how many may ask it at once.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use ghcr_cache_core::{Artifact, Config, Counter, Counters, Index, Known, StatsPage};
use tokio::sync::Semaphore;

use crate::registry::{NarSource, Registry, Unavailable};

/// Nothing could be said about a path: Nix should ask again later.
pub(crate) struct AskAgain;

/// The settings, the registry behind them and everything remembered.
pub struct Cache {
    config: Config,
    registry: Registry,
    index: Mutex<Index>,
    lookups: Semaphore,
    counters: Counters,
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
            index: Mutex::new(Index::new(20_000)),
            lookups: Semaphore::new(config.max_lookups()),
            counters: Counters::new(),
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
    }

    pub(crate) fn stats_json(&self) -> String {
        self.counters.json(self.now(), self.index().published())
    }

    pub(crate) fn stats_page(&self) -> String {
        StatsPage::render(self.config.repository(), &self.stats_json())
    }

    /// The artifact for `hash`, or None when it is not published.
    pub(crate) async fn artifact(&self, hash: &str) -> Result<Option<Arc<Artifact>>, AskAgain> {
        if let Some(known) = self.index().find(hash, self.now()) {
            return Ok(Self::published(known));
        }
        let waiting = Duration::from_secs(self.config.registry_timeout_secs() * 2);
        let Ok(Ok(_slot)) = tokio::time::timeout(waiting, self.lookups.acquire()).await else {
            self.count(Counter::LookupRefused);
            return Err(AskAgain);
        };
        // Another request may have asked while this one waited.
        if let Some(known) = self.index().find(hash, self.now()) {
            return Ok(Self::published(known));
        }
        let answer = self.registry.artifact(hash).await;
        let known = match self.checked(hash, answer)? {
            Some(artifact) => Known::Published(Arc::new(artifact)),
            None => Known::Absent,
        };
        let keep = match known {
            Known::Published(_) => 6 * 60 * 60,
            Known::Absent => self.config.absent_secs(),
        };
        let now = self.now();
        self.index().remember(hash, known.clone(), now, now + keep);
        Ok(Self::published(known))
    }

    /// The bytes of a published NAR.
    pub(crate) async fn nar(&self, hash: &str, nar: &Artifact) -> Result<NarSource, AskAgain> {
        let answer = self
            .registry
            .nar(nar.nar_digest(), self.config.redirect_nars())
            .await;
        let source = self.checked(hash, answer)?;
        if matches!(source, NarSource::Gone) {
            self.index().forget(hash);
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

    fn published(known: Known) -> Option<Arc<Artifact>> {
        match known {
            Known::Published(artifact) => Some(artifact),
            Known::Absent => None,
        }
    }

    /// Seconds since the start: a clock nobody can set back.
    fn now(&self) -> u64 {
        self.started.elapsed().as_secs()
    }

    fn index(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
