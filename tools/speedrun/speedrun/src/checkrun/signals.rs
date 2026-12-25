//! What the repository holds that decides which checks apply:
//! manifests, test folders, package scripts, lockfiles, Makefile
//! targets.

use crate::prelude::*;
use std::fs;

use speedrun_core::check::RepoSignals;
use speedrun_core::tree::FileMap;

use crate::repo::Repo;

/// The files that mark a package or a build.
#[derive(Clone, Copy)]
pub(crate) enum Manifest {
    Cargo,
    PackageJson,
    PyProject,
    GoMod,
    Flake,
    Makefile,
}

impl NameSet for Manifest {
    fn all() -> &'static [Self] {
        &[
            Self::Cargo,
            Self::PackageJson,
            Self::PyProject,
            Self::GoMod,
            Self::Flake,
            Self::Makefile,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Cargo => "Cargo.toml",
            Self::PackageJson => "package.json",
            Self::PyProject => "pyproject.toml",
            Self::GoMod => "go.mod",
            Self::Flake => "flake.nix",
            Self::Makefile => "Makefile",
        }
    }
}

impl Repo {
    pub(crate) fn gather_signals(&self, files: &FileMap) -> RepoSignals {
        let mut signals = RepoSignals::default();
        for path in files.keys() {
            let base = path.rsplit('/').next().unwrap_or(path);
            if Manifest::contains(base) {
                signals.manifests_mut().insert(path.clone());
            }
            if path.split('/').any(|c| c == "tests" || c == "test") || base.starts_with("test_") {
                signals.set_has_tests(true);
            }
        }

        if let Ok(text) = fs::read_to_string(self.root().join("package.json")) {
            for script in ["test", "lint", "typecheck"] {
                if text.has_json_script(script) {
                    signals.scripts_mut().insert(script.to_string());
                }
            }
            signals.set_package_manager(Some(self.root().package_manager().to_string()));
        }

        // Per-package JS facts for monorepos: scripts keyed by the
        // directory holding each package.json, package manager by the
        // directory holding each lockfile found in the tree.
        for path in files.keys() {
            let base = path.rsplit('/').next().unwrap_or(path);
            let dir = path.rsplit_once('/').map_or_default(|(d, _)| d.to_string());
            if base == "package.json" {
                if let Ok(text) = fs::read_to_string(self.root().join(path)) {
                    let set = signals
                        .package_scripts_mut()
                        .entry(dir.clone())
                        .or_default();
                    for script in ["test", "lint", "typecheck"] {
                        if text.has_json_script(script) {
                            set.insert(script.to_string());
                        }
                    }
                }
            }
            let pm = match base {
                "bun.lockb" | "bun.lock" => Some("bun"),
                "pnpm-lock.yaml" => Some("pnpm"),
                "yarn.lock" => Some("yarn"),
                "package-lock.json" => Some("npm"),
                _ => None,
            };
            if let Some(pm) = pm {
                signals
                    .package_managers_mut()
                    .entry(dir)
                    .or_insert_with(|| pm.to_string());
            }
        }

        if let Ok(text) = fs::read_to_string(self.root().join("pyproject.toml")) {
            for marker in ["pytest", "ruff", "mypy"] {
                if text.contains(marker) {
                    signals.scripts_mut().insert(marker.to_string());
                }
            }
        }
        if let Ok(text) = fs::read_to_string(self.root().join("Makefile")) {
            for line in text.lines() {
                if line.starts_with(|c: char| c.is_whitespace()) || line.starts_with('#') {
                    continue;
                }
                if let Some((target, _)) = line.split_once(':') {
                    let target = target.trim();
                    if !target.is_empty()
                        && target
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                    {
                        signals.make_targets_mut().insert(target.to_string());
                    }
                }
            }
        }
        signals
    }
}

pub(crate) trait JsonScript {
    fn has_json_script(&self, name: &str) -> bool;
}

impl JsonScript for str {
    fn has_json_script(&self, name: &str) -> bool {
        let needle = format!("\"{name}\"");
        let mut from = 0;
        while let Some(pos) = self[from..].find(&needle) {
            let after = &self[from + pos + needle.len()..];
            let after = after.trim_start();
            if after.starts_with(':') {
                return true;
            }
            from += pos + needle.len();
        }
        false
    }
}

pub(crate) trait PackageManager {
    fn package_manager(&self) -> &'static str;
}

impl PackageManager for std::path::Path {
    fn package_manager(&self) -> &'static str {
        for (file, pm) in [
            ("bun.lockb", "bun"),
            ("bun.lock", "bun"),
            ("pnpm-lock.yaml", "pnpm"),
            ("yarn.lock", "yarn"),
        ] {
            if self.join(file).exists() {
                return pm;
            }
        }
        "npm"
    }
}
