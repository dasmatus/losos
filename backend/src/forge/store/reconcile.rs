//! Making every repository's two sides agree on start: a `.git`
//! without a store is imported, a store without its `.git` exported,
//! the rest imported again (milliseconds when nothing changed).

use std::path::Path;

use super::Stores;
use losos_forge_core::store::{Direction, Sides};

/// How many repositories agree now, and how many could not be made to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Reconciled {
    ok: usize,
    failed: usize,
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
        let mut sides = Sides::default();
        for entry in entries.flatten() {
            sides.add(&entry.file_name().to_string_lossy());
        }
        for (name, direction) in sides.plan() {
            let git_dir = owner.join(name);
            let result = match direction {
                Direction::Import => self.import(&git_dir),
                Direction::Export => self.export(&git_dir),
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
