//! The workspace as `cargo metadata` describes it: each member's folder,
//! manifest and crate roots, and the Rust files under those folders.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use serde::Deserialize;

/// One member crate.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(name, manifest_path, targets), set(dependencies))]
pub(crate) struct Member {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
    metadata: Option<Metadata>,
    #[serde(default)]
    dependencies: Vec<Dependency>,
}

/// One line of a member's dependency tables.
#[derive(Debug, Deserialize)]
pub(crate) struct Dependency {
    name: String,
    /// `dev` or `build`; none for a normal dependency.
    kind: Option<String>,
}

/// `[package.metadata]`, the table read here.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Metadata {
    losos: Option<StdNeeds>,
}

/// `[package.metadata.losos]`: why a crate has std.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct StdNeeds {
    /// Why the crate itself needs std.
    std: Option<String>,
    /// The dependency that links std under a crate that is `no_std`.
    std_dependency: Option<String>,
}

/// One target of a member: a library, a binary, a test, a build script.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(src_path))]
pub(crate) struct Target {
    kind: Vec<String>,
    src_path: PathBuf,
}

/// `cargo metadata --no-deps`, the parts read here.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub(crate) struct Workspace {
    workspace_root: PathBuf,
    packages: Vec<Member>,
}

impl Target {
    fn is_library(&self) -> bool {
        self.kind.iter().any(|kind| {
            kind == "lib"
                || kind.ends_with("dylib")
                || kind.ends_with("staticlib")
                || kind == "rlib"
        })
    }
}

impl Member {
    pub(crate) fn dir(&self) -> &Path {
        self.manifest_path.parent().unwrap_or(Path::new(""))
    }

    fn needs(&self) -> Option<&StdNeeds> {
        self.metadata.as_ref()?.losos.as_ref()
    }

    pub(crate) fn std_reason(&self) -> Option<&str> {
        self.needs()?.std.as_deref().map(str::trim)
    }

    pub(crate) fn std_link(&self) -> Option<&str> {
        self.needs()?.std_dependency.as_deref().map(str::trim)
    }

    /// Whether `name` is a dependency the crate ships with.
    pub(crate) fn depends_on(&self, name: &str) -> bool {
        self.dependencies
            .iter()
            .any(|dependency| dependency.kind.is_none() && dependency.name == name)
    }

    /// Every library and program. A procedural macro runs in the compiler,
    /// and tests, examples and build scripts on the developer's machine.
    pub(crate) fn shipped(&self) -> impl Iterator<Item = &Target> {
        self.targets
            .iter()
            .filter(|target| target.is_library() || target.kind.iter().any(|kind| kind == "bin"))
    }

    pub(crate) fn has_library(&self) -> bool {
        self.targets.iter().any(Target::is_library)
    }
}

impl Workspace {
    /// The cargo that ran this (`$CARGO`), or the one on PATH.
    pub(crate) fn cargo() -> std::ffi::OsString {
        std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
    }

    pub(crate) fn load() -> Result<Workspace> {
        let output = Command::new(Self::cargo())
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
