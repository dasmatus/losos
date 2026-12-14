//! Go: test and vet per module holding a changed `.go` file (or a
//! changed go.mod).

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{job_in, push_job, scoped_id};
use super::packages::packages;
use super::{CheckJob, RepoSignals};

pub(crate) fn plan(signals: &RepoSignals, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
    if !changed.any_ext(&["go"]) && !changed.named("go.mod") {
        return;
    }
    let (dirs, groups) = packages(signals, changed, "go.mod", &["go"]);
    for cwd in groups.keys() {
        let dir = cwd.clone().unwrap_or_default();
        if !dirs.contains(&dir) {
            continue;
        }
        for (base, verb) in [("go-test", "test"), ("go-vet", "vet")] {
            let id = scoped_id(base, &dir);
            push_job(
                jobs,
                job_in(
                    id,
                    "go",
                    &[verb, "./..."],
                    "Go sources changed",
                    cwd.clone(),
                ),
            );
        }
    }
}
