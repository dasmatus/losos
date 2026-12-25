//! log, with a cold-cache read-ahead of the commits its last walk listed.

use crate::error::Result;
use crate::prelude::*;
use crate::repo::{CacheState, FsStore, HintLimit, HintUse, ReadHint, Repo};
use speedrun_core::ObjectId;
use std::collections::BTreeSet;

impl Repo {
    /// History as recorded: like `git log`, log reads snapshots and never
    /// scans the worktree, so it costs the commits it prints. Pending edits
    /// are recorded by the next command that writes (status, snapshot,
    /// diff, sync).
    pub(crate) fn log(&self, store: &mut FsStore, limit: usize) -> Result<()> {
        let (head, cache_state) = self.head_with_cache_state()?;
        let Some(head) = head else {
            out!("no snapshots yet in workspace '{}'", self.workspace());
            return Ok(());
        };
        // Read-ahead threads only pay for themselves on a cold cache, so a
        // warm log never opens the hint.
        let chosen = HintUse::First(if limit > 0 { limit } else { usize::MAX });
        let hint_path = self.meta_dir(self.workspace()).join("log-hint");
        let ((text, walked), hint) = match cache_state {
            CacheState::Cold => {
                store.read_ahead_then(&hint_path, &chosen, |s| s.log_text(head, limit))?
            }
            CacheState::Warm => (store.log_text(head, limit)?, Vec::new()),
        };
        text.print_all();
        if cache_state == CacheState::Cold && !hint.starts_with(&walked) {
            hint_path.write_hint(&walked);
        }
        Ok(())
    }
}

impl FsStore {
    /// The text log prints for `limit` commits from `head` (all when 0),
    /// and the commits it walked, for the hint.
    fn log_text(&mut self, head: ObjectId, limit: usize) -> Result<(String, Vec<ObjectId>)> {
        let mut text = String::new();
        let mut walked = Vec::new();
        let mut seen: BTreeSet<speedrun_core::ObjectId> = BTreeSet::new();
        let mut stack = vec![head];
        let mut shown = 0usize;
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            if limit > 0 && shown >= limit {
                break;
            }
            let c = self.commit_of(&id)?;
            if walked.len() < (HintLimit::Ids as usize) {
                walked.push(id);
            }
            shown += 1;
            let first = c.message().lines().next().unwrap_or("");
            out_to!(
                text,
                "{} {} {}",
                id.short(),
                crate::repo::UnixSecs::new(c.time()).format(),
                c.author()
            );
            if c.parents().len() > 1 {
                let ps: Vec<String> = c
                    .parents()
                    .iter()
                    .map(speedrun_core::ObjectId::short)
                    .collect();
                out_to!(text, "  parents: {}", ps.join(", "));
            }
            out_to!(text, "  {first}");
            for p in c.parents().iter().rev() {
                stack.push(*p);
            }
        }
        Ok((text, walked))
    }
}
