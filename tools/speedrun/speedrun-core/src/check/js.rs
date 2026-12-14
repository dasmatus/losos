//! JavaScript and TypeScript: the package's own test, lint and
//! typecheck scripts, per package holding a changed file (or a
//! changed package.json), with that package's package manager.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::ScopedId;
use super::{CheckJob, RepoSignals};
use crate::prelude::*;

/// The file extensions of JavaScript and TypeScript sources.
#[derive(Clone, Copy)]
pub(crate) enum JsExt {
    Js,
    Jsx,
    Ts,
    Tsx,
    Mjs,
    Cjs,
    Mts,
    Cts,
}

impl NameSet for JsExt {
    fn all() -> &'static [Self] {
        &[
            Self::Js,
            Self::Jsx,
            Self::Ts,
            Self::Tsx,
            Self::Mjs,
            Self::Cjs,
            Self::Mts,
            Self::Cts,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Js => "js",
            Self::Jsx => "jsx",
            Self::Ts => "ts",
            Self::Tsx => "tsx",
            Self::Mjs => "mjs",
            Self::Cjs => "cjs",
            Self::Mts => "mts",
            Self::Cts => "cts",
        }
    }
}

impl AsRef<str> for JsExt {
    fn as_ref(&self) -> &str {
        self.name()
    }
}

impl RepoSignals {
    pub(crate) fn plan_js(&self, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
        if !changed.any_ext(JsExt::all()) && !changed.named("package.json") {
            return;
        }
        let (dirs, groups) = self.packages(changed, "package.json", JsExt::all());
        for cwd in groups.keys() {
            let dir = cwd.clone().unwrap_or_default();
            if !dirs.contains(&dir) {
                continue;
            }
            let scripts = self.package_scripts.get(&dir).unwrap_or(&self.scripts);
            let pm = self
                .package_managers
                .get(&dir)
                .or(self.package_manager.as_ref())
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
                let id = (alloc::format!("js-{script}")).scoped(&dir);
                let reason = alloc::format!("{script} script exists and JS/TS changed");
                jobs.push(CheckJob::in_dir(id, pm, args, &reason, cwd.clone()));
            }
        }
    }
}
