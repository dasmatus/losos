//! The cache: what is stored, what is pulled, who waits for whom.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::{Duration, SystemTime},
};

use ghcr_cache_core::{Config, Failures, Route};
use oci_client::blocking::Client;

use crate::{pull::Pull, slots::PullSlots, stats::Stats};

/// Stored artifacts plus the locks and bounds around pulling them.
pub struct Cache {
    config: Config,
    failures: Mutex<Failures>,
    locks: Mutex<BTreeMap<String, Arc<Mutex<()>>>>,
    slots: PullSlots,
    staging_counter: AtomicUsize,
    client: Client,
    stats: Stats,
}

impl Cache {
    /// A cache over a fresh registry client built for `config`.
    #[must_use]
    pub fn new(config: Config) -> Cache {
        let slots = PullSlots::new(config.max_pulls());
        let client = Pull::client(&config);
        Cache {
            config,
            failures: Mutex::new(Failures::new()),
            locks: Mutex::new(BTreeMap::new()),
            slots,
            staging_counter: AtomicUsize::new(0),
            client,
            stats: Stats::new(),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub(crate) fn stats(&self) -> &Stats {
        &self.stats
    }

    /// The cache directory for one hash's narinfo.
    pub fn narinfo_file(&self, hash: &str) -> PathBuf {
        self.cache_root().join(format!("{hash}.narinfo"))
    }

    /// The cache directory for one hash's NAR file.
    pub fn nar_file(&self, hash: &str, nar_name: &str) -> PathBuf {
        self.cache_root().join("nar").join(hash).join(nar_name)
    }

    pub(crate) fn cache_root(&self) -> PathBuf {
        PathBuf::from(self.config.cache_dir())
    }

    /// Whether the artifact for `hash` is stored and servable.
    pub(crate) fn cached_artifact(&self, hash: &str) -> bool {
        self.narinfo_file(hash).is_file() && self.cached_nar_name(hash).is_some()
    }

    /// The single stored NAR name for `hash`, exactly as served.
    pub(crate) fn cached_nar_name(&self, hash: &str) -> Option<String> {
        let directory = self.cache_root().join("nar").join(hash);
        let entries = fs::read_dir(directory).ok()?;
        let mut found: Option<String> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            let name = path.file_name()?.to_string_lossy().into_owned();
            if path.is_file() && Route::is_nar_name(&name) {
                if found.is_some() {
                    return None;
                }
                found = Some(name);
            }
        }
        found
    }

    /// Ensures `hash` is stored, pulling it from the registry on a miss.
    pub fn fetch_artifact(&self, hash: &str) -> bool {
        self.sweep();
        if self.cached_artifact(hash) {
            return true;
        }
        let path_lock = self.lock_for(hash);
        let _guard = path_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.cached_artifact(hash) {
            return true;
        }
        {
            let mut failures = self
                .failures
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if failures.refuse(
                hash,
                Self::now_secs(),
                self.config.failure_limit(),
                self.config.cooldown_secs(),
            ) {
                return false;
            }
        }
        if !self.slots.acquire_timeout(Duration::from_secs(120)) {
            self.stats.mark_pull_refused();
            return false;
        }
        let fetched = self.fetch_and_store(hash);
        self.slots.release();
        fetched
    }

    fn lock_for(&self, hash: &str) -> Arc<Mutex<()>> {
        let mut locks = self
            .locks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        locks
            .entry(hash.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }

    fn fetch_and_store(&self, hash: &str) -> bool {
        let staging = match self.staging_dir(hash) {
            Ok(created) => created,
            Err(error) => {
                eprintln!("losos-ghcr-cache: pull {hash} cannot stage: {error}");
                return false;
            }
        };
        if !Pull::run(&self.client, &self.config, hash, &staging) {
            self.stats.mark_pull_fail();
            self.record_failure(hash);
            let _removed = fs::remove_dir_all(&staging);
            return false;
        }
        let stored = self.store_staged(hash, &staging);
        let _removed = fs::remove_dir_all(&staging);
        if stored {
            self.stats.mark_pull_ok();
        } else {
            self.stats.mark_pull_fail();
        }
        stored
    }

    pub(crate) fn clear_failure(&self, hash: &str) {
        let mut failures = self
            .failures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        failures.clear(hash);
    }

    fn record_failure(&self, hash: &str) {
        let mut failures = self
            .failures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        failures.record(hash, Self::now_secs());
    }

    fn staging_dir(&self, hash: &str) -> std::io::Result<PathBuf> {
        let root = self.cache_root();
        fs::create_dir_all(&root)?;
        for _attempt in 0..100 {
            let counter = self.staging_counter.fetch_add(1, Ordering::Relaxed);
            let candidate = root.join(format!(".pull-{}-{hash}-{counter}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => return Ok(candidate),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "no free staging directory",
        ))
    }

    pub(crate) fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or_default(|elapsed| elapsed.as_secs())
    }

    pub(crate) fn root_path(&self) -> &Path {
        Path::new(self.config.cache_dir())
    }
}
