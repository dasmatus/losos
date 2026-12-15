//! Making every repository's two sides agree on start: a `.git`
//! without a store is imported, a store without its `.git` exported,
//! the rest imported again (milliseconds when nothing changed).

use std::collections::BTreeSet;
use std::path::Path;

use super::Stores;

/// How many repositories agree now, and how many could not be made to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reconciled {
    pub(crate) ok: usize,
    pub(crate) failed: usize,
}

impl Stores<'_> {
    pub(crate) fn reconcile(&self) -> Reconciled {
        let mut done = Reconciled::default();
        if self.0.speedrun.is_none() {
            return done;
        }
        let Ok(owners) = std::fs::read_dir(self.0.repositories()) else {
            return done;
        };
        for owner in owners.flatten() {
            self.reconcile_owner(&owner.path(), &mut done);
        }
        done
    }

    fn reconcile_owner(&self, owner: &Path, done: &mut Reconciled) {
        let Ok(entries) = std::fs::read_dir(owner) else {
            return;
        };
        let mut gits = BTreeSet::new();
        let mut stores = BTreeSet::new();
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(base) = name.strip_suffix(".git") {
                gits.insert(base.to_string());
            } else if let Some(base) = name.strip_suffix(".speedrun") {
                stores.insert(base.to_string());
            }
        }
        for base in gits.union(&stores) {
            let git_dir = owner.join(format!("{base}.git"));
            let result = if gits.contains(base) {
                self.import(&git_dir)
            } else {
                self.export(&git_dir)
            };
            match result {
                Ok(line) => {
                    tracing::debug!(repo = %git_dir.display(), "{line}");
                    done.ok += 1;
                }
                Err(e) => {
                    tracing::error!(repo = %git_dir.display(), error = %e, "speedrun store out of step");
                    done.failed += 1;
                }
            }
        }
    }
}
