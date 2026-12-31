//! Which imports are on their way, so that deleting a repository can stop
//! the one that fills it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One import, as its thread and whoever may stop it hold it.
#[derive(Clone, Default)]
pub(super) struct Going {
    called_off: Arc<AtomicBool>,
}

impl Going {
    pub(super) fn is_called_off(&self) -> bool {
        self.called_off.load(Ordering::Acquire)
    }
}

/// The imports that have not ended, by the id of their repository.
#[derive(Default)]
pub(super) struct UnderWay {
    imports: Mutex<BTreeMap<i64, Going>>,
}

impl UnderWay {
    fn imports(&self) -> MutexGuard<'_, BTreeMap<i64, Going>> {
        self.imports.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn begin(&self, repo_id: i64) -> Going {
        let going = Going::default();
        self.imports().insert(repo_id, going.clone());
        going
    }

    pub(super) fn call_off(&self, repo_id: i64) {
        if let Some(going) = self.imports().remove(&repo_id) {
            going.called_off.store(true, Ordering::Release);
        }
    }

    /// `going` has ended. A newer import of the same id stays listed.
    pub(super) fn end(&self, repo_id: i64, going: &Going) {
        let mut imports = self.imports();
        let same = |listed: &Going| Arc::ptr_eq(&listed.called_off, &going.called_off);
        if imports.get(&repo_id).is_some_and(same) {
            imports.remove(&repo_id);
        }
    }
}
