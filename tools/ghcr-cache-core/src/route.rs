//! Request targets, classified the way Nix asks for them.

/// What a request path asks for, borrowed from the path itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route<'path> {
    CacheInfo,
    Index,
    /// A file of the stats page, by its path in the built folder.
    Page(&'path str),
    StatsJson,
    NarInfo(&'path str),
    Nar {
        hash: &'path str,
        nar_name: &'path str,
    },
    NotFound,
}

impl<'path> Route<'path> {
    /// Classifies a request path that carries no query string.
    #[must_use]
    pub fn parse(target: &'path str) -> Route<'path> {
        let path = target.trim_start_matches('/');
        match path {
            "" => Route::Index,
            "nix-cache-info" => Route::CacheInfo,
            "stats" | "stats/" => Route::Page("index.html"),
            "stats.json" => Route::StatsJson,
            _ => path
                .strip_prefix("stats/")
                .map(Route::Page)
                .or_else(|| Self::artifact(path))
                .unwrap_or(Route::NotFound),
        }
    }

    fn artifact(path: &'path str) -> Option<Route<'path>> {
        if let Some(hash) = path.strip_suffix(".narinfo") {
            return Self::is_store_hash(hash).then_some(Route::NarInfo(hash));
        }
        let (hash, nar_name) = path.strip_prefix("nar/")?.split_once('/')?;
        (Self::is_store_hash(hash) && Self::is_nar_name(nar_name))
            .then_some(Route::Nar { hash, nar_name })
    }

    /// A Nix store hash: 32 chars of Nix's base-32 alphabet.
    #[must_use]
    pub fn is_store_hash(value: &str) -> bool {
        value.len() == 32 && value.bytes().all(Self::is_store_digit)
    }

    /// A NAR file name: 1 to 64 store-alphabet chars, then its suffix.
    #[must_use]
    pub fn is_nar_name(value: &str) -> bool {
        [".nar.zst", ".nar.xz", ".nar.bz2", ".nar"]
            .into_iter()
            .find_map(|suffix| value.strip_suffix(suffix))
            .is_some_and(|stem| {
                (1..=64).contains(&stem.len()) && stem.bytes().all(Self::is_store_digit)
            })
    }

    fn is_store_digit(digit: u8) -> bool {
        matches!(digit, b'0'..=b'9' | b'a'..=b'd' | b'f'..=b'n' | b'p'..=b's' | b'v'..=b'z')
    }
}
