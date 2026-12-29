//! Settings, parsed once from name/value pairs the caller supplies.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
};
use core::str::FromStr;

/// Every setting the proxy runs on. Environment access stays with the
/// caller: this parses pairs, so the rules test without a process.
#[derive(Clone, Debug)]
pub struct Config {
    host: String,
    port: u16,
    listen_fds: u32,
    listen_pid: u32,
    server_version: String,
    repository: String,
    pull_timeout_secs: u64,
    registry_url: String,
    cache_dir: String,
    keep_seconds: i64,
    failure_limit: u32,
    cooldown_secs: u64,
    max_pulls: usize,
    store_dir: String,
    priority: String,
    want_mass_query: String,
}

impl Config {
    /// Parses pairs with the proxy's defaults, grouped as the old script
    /// grouped them: listen, upstream, storage, protection, cache info.
    #[must_use]
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        let values: BTreeMap<String, String> = pairs.into_iter().collect();
        Config {
            host: Self::text_from(&values, "LOSOS_GHCR_CACHE_HOST", "127.0.0.1"),
            port: Self::number_from(&values, "LOSOS_GHCR_CACHE_PORT", 8787),
            listen_fds: Self::number_from(&values, "LISTEN_FDS", 0),
            listen_pid: Self::number_from(&values, "LISTEN_PID", 0),
            server_version: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE_SERVER_VERSION",
                "LosOS-GHCR-Cache/1",
            ),
            repository: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE",
                "ghcr.io/dasmatus/losos/nix-cache",
            ),
            pull_timeout_secs: Self::number_from(&values, "LOSOS_GHCR_CACHE_PULL_TIMEOUT", 600),
            registry_url: Self::text_from(&values, "LOSOS_GHCR_CACHE_REGISTRY_URL", ""),
            cache_dir: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE_DIR",
                "/var/cache/losos-ghcr-cache",
            ),
            keep_seconds: Self::number_from(&values, "LOSOS_GHCR_CACHE_KEEP_SECONDS", 0),
            failure_limit: Self::number_from(&values, "LOSOS_GHCR_CACHE_FAILURE_LIMIT", 3),
            cooldown_secs: Self::number_from(&values, "LOSOS_GHCR_CACHE_COOLDOWN", 600),
            max_pulls: Self::number_from(&values, "LOSOS_GHCR_CACHE_MAX_PULLS", 4usize).max(1),
            store_dir: Self::text_from(&values, "LOSOS_GHCR_CACHE_STORE_DIR", "/nix/store"),
            priority: Self::text_from(&values, "LOSOS_GHCR_CACHE_PRIORITY", "25"),
            want_mass_query: Self::text_from(&values, "LOSOS_GHCR_CACHE_WANT_MASS_QUERY", "1"),
        }
    }

    fn text_from(values: &BTreeMap<String, String>, key: &str, fallback: &str) -> String {
        values
            .get(key)
            .filter(|value| !value.is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    fn number_from<Value: FromStr>(
        values: &BTreeMap<String, String>,
        key: &str,
        fallback: Value,
    ) -> Value {
        values
            .get(key)
            .and_then(|value| value.parse::<Value>().ok())
            .unwrap_or(fallback)
    }

    /// The `nix-cache-info` body: store dir, mass query and priority.
    #[must_use]
    pub fn cache_info_body(&self) -> String {
        format!(
            "StoreDir: {}\nWantMassQuery: {}\nPriority: {}\n",
            self.store_dir, self.want_mass_query, self.priority
        )
    }

    /// The OCI reference for one hash, and whether it speaks plain HTTP.
    /// A registry URL override (a local test registry) replaces the
    /// repository's host; `http://` selects the plain protocol.
    #[must_use]
    pub fn reference(&self, hash: &str) -> (String, bool) {
        let registry = self.registry_url.trim_end_matches('/');
        if registry.is_empty() {
            return (
                format!("{}:{hash}", Self::bare_repository(&self.repository)),
                false,
            );
        }
        let plain_http = registry.starts_with("http://");
        let host = Self::bare_repository(registry);
        let bare = Self::bare_repository(&self.repository);
        let name = bare.split_once('/').map_or(bare, |(_host, rest)| rest);
        (format!("{host}/{name}:{hash}"), plain_http)
    }

    fn bare_repository(repository: &str) -> &str {
        let trimmed = repository.trim_end_matches('/');
        trimmed
            .strip_prefix("https://")
            .or_else(|| trimmed.strip_prefix("http://"))
            .unwrap_or(trimmed)
    }

    /// Socket activation applies only to the process systemd started.
    #[must_use]
    pub fn socket_activation(&self, current_pid: u32) -> bool {
        self.listen_fds >= 1 && self.listen_pid == current_pid
    }

    /// Whether an artifact modified at `modified_secs` is past keeping.
    #[must_use]
    pub fn is_stale(&self, modified_secs: u64, now_secs: u64) -> bool {
        let Ok(keep) = u64::try_from(self.keep_seconds) else {
            return false;
        };
        keep > 0 && modified_secs.saturating_add(keep) < now_secs
    }

    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    #[must_use]
    pub fn server_version(&self) -> &str {
        &self.server_version
    }

    #[must_use]
    pub fn repository(&self) -> &str {
        &self.repository
    }

    #[must_use]
    pub fn pull_timeout_secs(&self) -> u64 {
        self.pull_timeout_secs
    }

    #[must_use]
    pub fn registry_url(&self) -> &str {
        &self.registry_url
    }

    #[must_use]
    pub fn cache_dir(&self) -> &str {
        &self.cache_dir
    }

    #[must_use]
    pub fn keep_seconds(&self) -> i64 {
        self.keep_seconds
    }

    #[must_use]
    pub fn failure_limit(&self) -> u32 {
        self.failure_limit
    }

    #[must_use]
    pub fn cooldown_secs(&self) -> u64 {
        self.cooldown_secs
    }

    #[must_use]
    pub fn max_pulls(&self) -> usize {
        self.max_pulls
    }

    #[must_use]
    pub fn store_dir(&self) -> &str {
        &self.store_dir
    }
}
