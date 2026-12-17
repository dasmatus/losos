//! The workspace as `cargo metadata` describes it: each member's folder,
//! manifest and crate roots, and the Rust files under those folders.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

/// One member crate.
#[derive(Debug, Deserialize)]
pub(crate) struct Member {
    pub(crate) manifest_path: PathBuf,
    pub(crate) targets: Vec<Target>,
}

/// One target of a member: a library, a binary, a test, a build script.
#[derive(Debug, Deserialize)]
pub(crate) struct Target {
    pub(crate) src_path: PathBuf,
}

/// `cargo metadata --no-deps`, the parts read here.
#[derive(Debug, Deserialize)]
pub(crate) struct Workspace {
    pub(crate) workspace_root: PathBuf,
    pub(crate) packages: Vec<Member>,
}

impl Member {
    pub(crate) fn dir(&self) -> &Path {
        self.manifest_path.parent().unwrap_or(Path::new(""))
    }
}

impl Workspace {
    /// Asks the cargo that ran this (`$CARGO`), or the one on PATH.
    pub(crate) fn load() -> Result<Workspace> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .output()
            .context("cannot run `cargo metadata`")?;
        if !output.status.success() {
            bail!(
                "`cargo metadata` failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        serde_json::from_slice(&output.stdout).context("cannot read `cargo metadata`'s answer")
    }

    /// The member whose folder holds `path` most closely.
    pub(crate) fn member_of(&self, path: &Path) -> Option<&Member> {
        self.packages
            .iter()
            .filter(|member| path.starts_with(member.dir()))
            .max_by_key(|member| member.dir().components().count())
    }

    /// `path` as the baseline names it: relative to the root, with `/`.
    pub(crate) fn relative(&self, path: &Path) -> String {
        let inside = path.strip_prefix(&self.workspace_root).unwrap_or(path);
        inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// Every `.rs` file in a member's folder, sorted, none twice. Build
    /// output, hidden folders and the `excluded` prefixes are skipped.
    pub(crate) fn rust_files(&self, excluded: &[String]) -> Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for member in &self.packages {
            self.walk(member.dir(), excluded, &mut found)?;
        }
        found.sort();
        found.dedup();
        Ok(found)
    }

    fn walk(&self, dir: &Path, excluded: &[String], found: &mut Vec<PathBuf>) -> Result<()> {
        let entries =
            std::fs::read_dir(dir).with_context(|| format!("cannot list {}", dir.display()))?;
        for entry in entries {
            let path = entry?.path();
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            let name = name.unwrap_or_default();
            if name.starts_with('.') || name == "target" || self.is_excluded(&path, excluded) {
                continue;
            }
            if path.is_dir() {
                self.walk(&path, excluded, found)?;
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
        Ok(())
    }

    /// Whether the baseline's `exclude` list names `path` (prefixes).
    pub(crate) fn is_excluded(&self, path: &Path, excluded: &[String]) -> bool {
        let relative = self.relative(path);
        excluded
            .iter()
            .any(|prefix| relative.starts_with(prefix.as_str()))
    }
}
