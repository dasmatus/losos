//! The flags of `speedrun cache`.

use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub(crate) enum CacheCmd {
    /// Hash files (or stdin) into a cache key.
    Key { files: Vec<PathBuf> },
    /// Store paths under NAME for KEY material.
    Put {
        name: String,
        #[arg(long)]
        key: String,
        paths: Vec<PathBuf>,
    },
    /// Restore an artifact into DEST (empty dir recommended).
    Get {
        name: String,
        #[arg(long)]
        key: Option<String>,
        /// Restore the most recently stored entry for NAME.
        #[arg(long)]
        latest: bool,
        dest: PathBuf,
    },
    /// List cached artifacts.
    List,
    /// Sizes: object store, check cache, cargo target cache.
    Stats,
    /// Drop check-cache entries and cargo target dirs older than N days.
    Prune {
        #[arg(long, default_value_t = 30)]
        max_age_days: u64,
    },
}
