//! Workspace refs on either side, and planning and copying the
//! objects one side lacks.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use speedrun_core::hash::ObjectId;
use speedrun_core::sync::{plan_delta, plan_transfer};

use crate::error::{Fail, Result};
use crate::repo::FsStore;

pub(crate) fn ref_in(common: &Path, workspace: &str) -> Option<ObjectId> {
    fs::read_to_string(common.join("refs/workspaces").join(workspace))
        .ok()
        .and_then(|t| ObjectId::from_hex(t.trim()).ok())
}

pub(crate) fn set_ref_in(common: &Path, workspace: &str, id: ObjectId) -> Result<()> {
    crate::repo::write_ref(&common.join("refs/workspaces").join(workspace), id)
}

/// The objects a store was seen to hold.
pub(crate) type Present = Arc<HashSet<ObjectId>>;

/// The objects `dst` lacks for `head`, and the set `dst` was seen to
/// hold if it had to be scanned. `dst` holds everything `base`
/// reaches (a ref moves only after its objects landed), so a move on
/// from `base` sends the tree delta and checks each object on
/// arrival, with no scan of `dst` and no walk of the whole history.
/// Anything else plans against a scan.
pub(crate) fn plan(
    src: &mut FsStore,
    dst: &FsStore,
    head: ObjectId,
    base: Option<ObjectId>,
) -> Result<(Vec<ObjectId>, Option<Present>)> {
    let delta = match base {
        Some(base) if base == head => Some(Vec::new()),
        Some(base) => plan_delta(src, head, base, 4096)?,
        None => None,
    };
    if let Some(plan) = delta {
        return Ok((plan, None));
    }
    let have = dst.scan_objects()?;
    let plan = plan_transfer(src, head, &have)?;
    Ok((plan, Some(Arc::new(have.iter().copied().collect()))))
}

pub(crate) fn copy_plan(
    src: &FsStore,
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
    let src_common = src.common.clone();
    let dst_common = dst.common.clone();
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
