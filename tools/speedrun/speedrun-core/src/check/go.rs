//! Go: test and vet per module holding a changed `.go` file (or a
//! changed go.mod).

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{JobList, ScopedId};
use super::{CheckJob, RepoSignals};

impl RepoSignals {
    pub(crate) fn plan_go(&self, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
        if !changed.any_ext(&["go"]) && !changed.named("go.mod") {
            return;
        }
        let (dirs, groups) = self.packages(changed, "go.mod", &["go"]);
        for cwd in groups.keys() {
            let dir = cwd.clone().unwrap_or_default();
            if !dirs.contains(&dir) {
                continue;
            }
            for (base, verb) in [("go-test", "test"), ("go-vet", "vet")] {
                let id = base.scoped(&dir);
                jobs.push_unique(CheckJob::in_dir(
                    id,
                    "go",
                    &[verb, "./..."],
                    "Go sources changed",
                    cwd.clone(),
                ));
            }
        }
    }
}
