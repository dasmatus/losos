//! Reading this process's environment into the core configuration.

use ghcr_cache_core::Config;

use crate::cache::Cache;

impl Cache {
    /// Builds the cache from `LOSOS_GHCR_CACHE_*` and friends.
    #[must_use]
    pub fn from_env() -> Cache {
        let pairs: Vec<(String, String)> = std::env::vars_os()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.to_string_lossy().into_owned(),
                )
            })
            .collect();
        Cache::new(Config::from_pairs(pairs))
    }
}
