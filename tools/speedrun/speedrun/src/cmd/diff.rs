//! diff: the latest snapshot's changes, read from history.

use crate::error::Result;
use crate::prelude::*;
use crate::repo::{CacheState, FsStore, HintUse, ReadHint, Repo};
use speedrun_core::diff::LineDiff;
use speedrun_core::ObjectId;

impl Repo {
    /// The latest snapshot's changes, as recorded: like `log` (and `git
    /// show`), diff reads history and does not scan the worktree. On a cold
    /// cache it fetches, in parallel, the objects the last cold diff of the
    /// same head read.
    pub(crate) fn diff(&self, store: &mut FsStore) -> Result<()> {
        let (head, cache_state) = self.head_with_cache_state()?;
        let Some(head) = head else {
            out!("no snapshots yet");
            return Ok(());
        };
        if cache_state == CacheState::Warm {
            return store.print_diff_of(&head);
        }
        let hint_path = self.meta_dir(self.workspace()).join("diff-hint");
        store.record_reads();
        let ((), hint) = store.read_ahead_then(&hint_path, &HintUse::After(head), |s| {
            s.print_diff_of(&head)
        })?;
        let mut ids = vec![head];
        ids.extend(store.take_reads());
        if hint != ids {
            hint_path.write_hint(&ids);
        }
        Ok(())
    }
}

impl FsStore {
    /// Print what snapshot `head` changed against its first parent.
    fn print_diff_of(&mut self, head: &ObjectId) -> Result<()> {
        let commit = self.commit_of(head)?;
        let parent_tree = match commit.parents().first() {
            Some(p) => Some(self.commit_of(p)?.tree()),
            None => None,
        };
        let changes = self.changed_paths(parent_tree, Some(commit.tree()))?;
        if changes.is_empty() {
            out!("no differences");
            return Ok(());
        }
        let mut text = String::new();
        for change in &changes {
            out_to!(text, "diff {} ({})", change.path(), change.kind().word());
            let old = change
                .old()
                .map(|id| self.blob_bytes(&id).unwrap_or_default());
            let new = change
                .new()
                .map(|id| self.blob_bytes(&id).unwrap_or_default());
            let (old, new) = (old.unwrap_or_default(), new.unwrap_or_default());
            if old.is_binary() || new.is_binary() {
                out_to!(text, "  binary files differ");
                continue;
            }
            let old_text = String::from_utf8_lossy(&old);
            let new_text = String::from_utf8_lossy(&new);
            for line in old_text.diff_text(&new_text) {
                match line {
                    LineDiff::Del(l) => out_to!(text, "-{l}"),
                    LineDiff::Add(l) => out_to!(text, "+{l}"),
                    LineDiff::Same(_) => {}
                }
            }
        }
        text.print_all();
        Ok(())
    }
}
