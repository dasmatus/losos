//! Settings, parsed once from name/value pairs the caller supplies.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
};
use core::str::FromStr;

use crate::registry::Repository;

/// Every setting the proxy runs on. Environment access stays with the
/// caller: this parses pairs, so the rules test without a process.
#[derive(Clone, Debug)]
pub struct Config {
    host: String,
    port: u16,
    server_version: String,
    repository: String,
    registry_url: String,
    registry_timeout_secs: u64,
    max_lookups: usize,
    absent_secs: u64,
    redirect_nars: bool,
    store_dir: String,
    priority: String,
    want_mass_query: String,
    page_dir: String,
    upstream_url: String,
}

impl Config {
    /// Parses pairs with the proxy's defaults. The priority is above
    /// cache.nixos.org's 40, and Nix asks the lowest first: this cache is
    /// then asked only for paths cache.nixos.org does not have.
    #[must_use]
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        let values: BTreeMap<String, String> = pairs.into_iter().collect();
        Config {
            host: Self::text_from(&values, "LOSOS_GHCR_CACHE_HOST", "127.0.0.1"),
            port: Self::number_from(&values, "LOSOS_GHCR_CACHE_PORT", 8787),
            server_version: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE_SERVER_VERSION",
                "LosOS-GHCR-Cache/2",
            ),
            repository: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE",
                "ghcr.io/dasmatus/losos/nix-cache",
            ),
            registry_url: Self::text_from(&values, "LOSOS_GHCR_CACHE_REGISTRY_URL", ""),
            registry_timeout_secs: Self::number_from(
                &values,
                "LOSOS_GHCR_CACHE_REGISTRY_TIMEOUT",
                10u64,
            )
            .max(1),
            max_lookups: Self::number_from(&values, "LOSOS_GHCR_CACHE_MAX_LOOKUPS", 32usize).max(1),
            absent_secs: Self::number_from(&values, "LOSOS_GHCR_CACHE_ABSENT_SECONDS", 300),
            redirect_nars: Self::number_from(&values, "LOSOS_GHCR_CACHE_REDIRECT", 0u8) == 1,
            store_dir: Self::text_from(&values, "LOSOS_GHCR_CACHE_STORE_DIR", "/nix/store"),
            priority: Self::text_from(&values, "LOSOS_GHCR_CACHE_PRIORITY", "45"),
            want_mass_query: Self::text_from(&values, "LOSOS_GHCR_CACHE_WANT_MASS_QUERY", "1"),
            page_dir: Self::text_from(&values, "LOSOS_GHCR_CACHE_PAGE", ""),
            upstream_url: Self::text_from(
                &values,
                "LOSOS_GHCR_CACHE_UPSTREAM_URL",
                "https://cache.nixos.org",
            ),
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

    /// Where the registry keeps this cache.
    #[must_use]
    pub fn registry(&self) -> Repository {
        Repository::new(&self.repository, &self.registry_url)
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

    /// The folder of the built stats page, when this proxy serves it.
    #[must_use]
    pub fn page_dir(&self) -> Option<&str> {
        Some(self.page_dir.as_str()).filter(|folder| !folder.is_empty())
    }

    /// Where the public cache would describe the path of `hash`.
    #[must_use]
    pub fn upstream_narinfo(&self, hash: &str) -> String {
        format!("{}/{hash}.narinfo", self.upstream_url.trim_end_matches('/'))
    }

    /// Seconds one registry request may wait to connect or for bytes.
    #[must_use]
    pub fn registry_timeout_secs(&self) -> u64 {
        self.registry_timeout_secs
    }

    /// Registry lookups running at once.
    #[must_use]
    pub fn max_lookups(&self) -> usize {
        self.max_lookups
    }

    /// Seconds a path the registry lacks is answered from memory. Short,
    /// because CI may publish it at any moment.
    #[must_use]
    pub fn absent_secs(&self) -> u64 {
        self.absent_secs
    }

    /// Whether NARs are answered with a redirect to the registry's storage
    /// instead of passing through this process.
    #[must_use]
    pub fn redirect_nars(&self) -> bool {
        self.redirect_nars
    }
}
