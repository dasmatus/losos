//! JavaScript and TypeScript: the package's own test, lint and
//! typecheck scripts, per package holding a changed file (or a
//! changed package.json), with that package's package manager.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::{job_in, scoped_id};
use super::packages::packages;
use super::{CheckJob, RepoSignals};

const EXTS: [&str; 8] = ["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"];

pub(crate) fn plan(signals: &RepoSignals, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
    if !changed.any_ext(&EXTS) && !changed.named("package.json") {
        return;
    }
    let (dirs, groups) = packages(signals, changed, "package.json", &EXTS);
    for cwd in groups.keys() {
        let dir = cwd.clone().unwrap_or_default();
        if !dirs.contains(&dir) {
            continue;
        }
        let scripts = signals
            .package_scripts
            .get(&dir)
            .unwrap_or(&signals.scripts);
        let pm = signals
            .package_managers
            .get(&dir)
            .or(signals.package_manager.as_ref())
            .map_or("npm", |s| s.as_str());
        for script in ["test", "lint", "typecheck"] {
            if !scripts.contains(script) {
                continue;
            }
            let args: &[&str] = if pm == "npm" && script == "test" {
                &["test"]
            } else {
                &["run", script]
            };
            let id = scoped_id(&alloc::format!("js-{script}"), &dir);
            let reason = alloc::format!("{script} script exists and JS/TS changed");
            jobs.push(job_in(id, pm, args, &reason, cwd.clone()));
        }
    }
}
