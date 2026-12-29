//! Request targets, classified the way Nix asks for them.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// What a request path asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    CacheInfo,
    Index,
    Stats,
    StatsJson,
    NarInfo(String),
    Nar { hash: String, nar_name: String },
    NotFound,
}

impl Route {
    /// Classifies a request target, ignoring any query string.
    #[must_use]
    pub fn parse(target: &str) -> Route {
        let path = target
            .split('?')
            .next()
            .unwrap_or_default()
            .trim_start_matches('/');
        if path.is_empty() {
            return Route::Index;
        }
        if path == "nix-cache-info" {
            return Route::CacheInfo;
        }
        if path == "stats" {
            return Route::Stats;
        }
        if path == "stats.json" {
            return Route::StatsJson;
        }
        if let Some(hash) = path.strip_suffix(".narinfo") {
            if Self::is_store_hash(hash) && !path.contains('/') {
                return Route::NarInfo(hash.to_string());
            }
            return Route::NotFound;
        }
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() == 3
            && parts[0] == "nar"
            && Self::is_store_hash(parts[1])
            && Self::is_nar_name(parts[2])
        {
            return Route::Nar {
                hash: parts[1].to_string(),
                nar_name: parts[2].to_string(),
            };
        }
        Route::NotFound
    }

    /// A Nix store hash: 32 chars of Nix's base-32 alphabet.
    #[must_use]
    pub fn is_store_hash(value: &str) -> bool {
        value.len() == 32
            && value.chars().all(
                |digit| matches!(digit, '0'..='9' | 'a'..='d' | 'f'..='n' | 'p'..='s' | 'v'..='z'),
            )
    }

    /// A NAR file name: 1 to 64 store-alphabet chars, then its suffix.
    #[must_use]
    pub fn is_nar_name(value: &str) -> bool {
        for suffix in [".nar.zst", ".nar.xz", ".nar.bz2", ".nar"] {
            if let Some(stem) = value.strip_suffix(suffix) {
                return (1..=64).contains(&stem.len())
                    && stem
                        .chars()
                        .all(|digit| matches!(digit, '0'..='9' | 'a'..='d' | 'f'..='n' | 'p'..='s' | 'v'..='z'));
            }
        }
        false
    }
}
