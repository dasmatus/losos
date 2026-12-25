//! Workspace refs on either side, and planning and copying the
//! objects one side lacks.

use crate::prelude::*;
use std::collections::HashSet;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use speedrun_core::hash::ObjectId;

use crate::error::{Fail, Result};
use crate::repo::FsStore;

pub(crate) trait RemoteRefs {
    fn ref_in(&self, workspace: &str) -> Option<ObjectId>;

    fn set_ref_in(&self, workspace: &str, id: ObjectId) -> Result<()>;
}

impl RemoteRefs for std::path::Path {
    fn ref_in(&self, workspace: &str) -> Option<ObjectId> {
        fs::read_to_string(self.join("refs/workspaces").join(workspace))
            .ok()
            .and_then(|t| ObjectId::from_hex(t.trim()).ok())
    }

    fn set_ref_in(&self, workspace: &str, id: ObjectId) -> Result<()> {
        (self.join("refs/workspaces").join(workspace)).write_ref(id)
    }
}

/// The objects a store was seen to hold.
pub(crate) type Present = Arc<HashSet<ObjectId>>;

impl FsStore {
    /// The objects `dst` lacks for `head`, and what `dst` held if it was
    /// scanned. Moving on from `base` (whose objects `dst` has) sends the tree
    /// delta with no scan; anything else plans against a scan.
    pub(crate) fn plan_copy(
        &mut self,
        dst: &FsStore,
        head: ObjectId,
        base: Option<ObjectId>,
    ) -> Result<(Vec<ObjectId>, Option<Present>)> {
        let delta = match base {
            Some(base) if base == head => Some(Vec::new()),
            Some(base) => self.plan_delta(head, base, 4096)?,
            None => None,
        };
        if let Some(plan) = delta {
            return Ok((plan, None));
        }
        let have = dst.scan_objects();
        let plan = self.plan_transfer(head, &have)?;
        Ok((plan, Some(Arc::new(have.iter().copied().collect()))))
    }

    pub(crate) fn copy_plan(
        &self,
        dst: &FsStore,
        plan: &[ObjectId],
        jobs: usize,
        dst_present: Option<&Present>,
    ) -> Result<u64> {
        if plan.is_empty() {
            return Ok(0);
        }
        let next = AtomicUsize::new(0);
        let total = AtomicU64::new(0);
        let failed = AtomicBool::new(false);
        let err: Mutex<Option<String>> = Mutex::new(None);
        let src_common = self.common().clone();
        let dst_common = dst.common().clone();
        let workers = jobs.max(1).min(plan.len());
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| {
                    let mut mine_src = FsStore::new(&src_common);
                    // Destination seeded from the caller's scan, shared:
                    // a per-worker lazy scan would re-read the whole
                    // remote objects dir once per thread.
                    // Without a known set the destination checks each object
                    // by its path as it arrives.
                    let mut mine_dst = match dst_present {
                        Some(p) => FsStore::with_shared_present(&dst_common, p.clone()),
                        None => FsStore::new(&dst_common),
                    };
                    loop {
                        if failed.load(Ordering::SeqCst) {
                            break;
                        }
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        if i >= plan.len() {
                            break;
                        }
                        match mine_src.copy_raw_to(&plan[i], &mut mine_dst) {
                            Ok(n) => {
                                total.fetch_add(n, Ordering::SeqCst);
                            }
                            Err(e) => {
                                if let Ok(mut slot) = err.lock() {
                                    if slot.is_none() {
                                        *slot = Some(e.to_string());
                                    }
                                }
                                failed.store(true, Ordering::SeqCst);
                                break;
                            }
                        }
                    }
                });
            }
        });
        if let Some(msg) = err.lock().ok().and_then(|g| g.clone()) {
            return Err(Fail::new("speedrun::sync", msg));
        }
        Ok(total.load(Ordering::SeqCst))
    }
}
