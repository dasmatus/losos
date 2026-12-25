//! One pass over the owner's files: read what changed, forget what is gone.

use super::batch::{Batch, Fresh};
use super::walk::{Stamp, Walk};
use super::{Index, Stats};
use losos_db::{Result, Transaction, TransactionBehavior};
use std::collections::HashMap;
use std::path::Path;

/// Files forgotten in one transaction.
#[derive(Debug, Clone, Copy)]
enum Forget {
    Files = 32,
}

impl Index {
    /// Bring the index up to date with the files under `root`. `text` reads
    /// one file (its path and size) and says what text it has.
    /// # Errors
    /// When the index cannot be written.
    pub fn sync(
        &mut self,
        root: &Path,
        text: &dyn Fn(&Path, u64) -> Option<String>,
    ) -> anyhow::Result<Stats> {
        self.sweep()?;
        let mut known = self.known()?;
        let mut stats = Stats::default();
        let mut batch = Batch::new();
        for (path, stamp) in Walk::of(root) {
            stats.seen += 1;
            if known.remove(&path) != Some(stamp) {
                // Read outside the transaction, so a slow PDF holds no lock.
                let size = u64::try_from(stamp.1).unwrap_or(0);
                batch.add(Fresh {
                    text: text(&root.join(&path), size),
                    path,
                    stamp,
                });
                if batch.full() {
                    self.write(batch, &mut stats)?;
                    batch = Batch::new();
                }
            }
        }
        self.write(batch, &mut stats)?;
        // The walk did not meet the files that are left.
        let gone: Vec<String> = known.into_keys().collect();
        for some in gone.chunks(Forget::Files as usize) {
            self.forget(some)?;
            stats.removed += some.len();
        }
        self.merge_if_many_gone()?;
        let done = "INSERT OR REPLACE INTO meta (key, value) VALUES ('complete', '1')";
        self.tables.execute(done, [])?;
        Ok(stats)
    }

    /// What each file looked like when it was read.
    fn known(&self) -> Result<HashMap<String, Stamp>> {
        self.tables
            .prepare("SELECT path, mtime, size FROM files")?
            .query_map([], |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))))?
            .collect()
    }

    fn write(&mut self, batch: Batch, stats: &mut Stats) -> anyhow::Result<()> {
        let change = self.change()?;
        batch.write(&change, stats)?;
        change.commit()?;
        self.merge_full_levels()
    }

    fn forget(&mut self, gone: &[String]) -> Result<()> {
        let change = self.change()?;
        for path in gone {
            Batch::drop_text(&change, path)?;
            change
                .prepare_cached("DELETE FROM files WHERE path = ?1")?
                .execute([path.as_str()])?;
        }
        change.commit()
    }

    pub(super) fn change(&mut self) -> Result<Transaction<'_>> {
        self.tables
            .transaction_with_behavior(TransactionBehavior::Immediate)
    }
}
