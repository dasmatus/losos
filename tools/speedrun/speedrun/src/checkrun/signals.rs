//! What the repository holds that decides which checks apply:
//! manifests, test folders, package scripts, lockfiles, Makefile
//! targets.

use std::fs;
use std::path::Path;

use speedrun_core::check::RepoSignals;
use speedrun_core::tree::FileMap;

use crate::repo::Repo;

const MANIFESTS: [&str; 6] = [
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "go.mod",
    "flake.nix",
    "Makefile",
];

pub(crate) fn gather_signals(repo: &Repo, files: &FileMap) -> RepoSignals {
    let mut signals = RepoSignals::default();
    for path in files.keys() {
        let base = path.rsplit('/').next().unwrap_or(path);
        if MANIFESTS.contains(&base) {
            signals.manifests.insert(path.clone());
        }
        if path.split('/').any(|c| c == "tests" || c == "test") || base.starts_with("test_") {
            signals.has_tests = true;
        }
    }

    if let Ok(text) = fs::read_to_string(repo.root.join("package.json")) {
        for script in ["test", "lint", "typecheck"] {
            if has_json_script(&text, script) {
                signals.scripts.insert(script.to_string());
            }
        }
        signals.package_manager = Some(package_manager(&repo.root).to_string());
    }

    // Per-package JS facts for monorepos: scripts keyed by the
    // directory holding each package.json, package manager by the
    // directory holding each lockfile found in the tree.
    for path in files.keys() {
        let base = path.rsplit('/').next().unwrap_or(path);
        let dir = path
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_default();
        if base == "package.json" {
            if let Ok(text) = fs::read_to_string(repo.root.join(path)) {
                let set = signals.package_scripts.entry(dir.clone()).or_default();
                for script in ["test", "lint", "typecheck"] {
                    if has_json_script(&text, script) {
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
                .package_managers
                .entry(dir)
                .or_insert_with(|| pm.to_string());
        }
    }

    if let Ok(text) = fs::read_to_string(repo.root.join("pyproject.toml")) {
        for marker in ["pytest", "ruff", "mypy"] {
            if text.contains(marker) {
                signals.scripts.insert(marker.to_string());
            }
        }
    }
    if let Ok(text) = fs::read_to_string(repo.root.join("Makefile")) {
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
                    signals.make_targets.insert(target.to_string());
                }
            }
        }
    }
    signals
}

fn has_json_script(text: &str, name: &str) -> bool {
    let needle = format!("\"{name}\"");
    let mut from = 0;
    while let Some(pos) = text[from..].find(&needle) {
        let after = &text[from + pos + needle.len()..];
        let after = after.trim_start();
        if after.starts_with(':') {
            return true;
        }
        from += pos + needle.len();
    }
    false
}

fn package_manager(root: &Path) -> &'static str {
    for (file, pm) in [
        ("bun.lockb", "bun"),
        ("bun.lock", "bun"),
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
    ] {
        if root.join(file).exists() {
            return pm;
        }
    }
    "npm"
}
