//! Walking the folder beside the cache of its files.

use super::super::{Repo, StatCache, WalkCtx, Walked};
use crate::error::Result;
use crate::repo::stat_cache::StatCacheFile;
use crate::repo::walk::WorkTree;

impl Repo {
    /// The full walk, with the stat cache read on a thread of its own
    /// meanwhile: neither needs the other until the walk is done.
    pub(super) fn walk_beside_cache(
        &self,
        ctx: &WalkCtx,
        cache_path: &std::path::Path,
        walkers: usize,
    ) -> Result<(Walked, StatCache)> {
        let (walked, cache) = std::thread::scope(|s| {
            let loading = s.spawn(|| cache_path.load_stat_cache());
            let walked = self.root().walk_tree("", ctx, walkers);
            (walked, loading.join().unwrap_or_default())
        });
        Ok((walked?, cache))
    }
}
