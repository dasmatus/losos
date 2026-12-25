//! Writing only inside the folder a file belongs to.

use anyhow::Context;
use std::path::{Component, Path, PathBuf};

/// Writing only inside the folder a file belongs to.
pub(crate) struct Confined;

impl Confined {
    /// Join `rel` onto `root` only when `rel` cannot walk out of `root`.
    // Absolute paths, `..`, `.` and other non-[`Component::Normal`] parts are
    // refused. The root is canonicalised, then the joined path is canonicalised
    // (when it already exists) and checked to stay under that root, before any
    // caller opens or creates it. The final name is not followed, so a write can
    // replace a last-component symlink instead of writing through it.
    pub(crate) fn join_under(root: &Path, rel: impl AsRef<Path>) -> anyhow::Result<PathBuf> {
        let rel = rel.as_ref();
        let rel_text = rel
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("path is not valid utf-8"))?;
        if rel_text.contains("..") {
            anyhow::bail!("refusing a path that leaves its directory");
        }
        if rel.is_absolute() {
            anyhow::bail!("path must be relative to the allowed directory");
        }
        if rel_text.is_empty()
            || rel_text
                .split(['/', '\\'])
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            anyhow::bail!("refusing a path that leaves its directory");
        }
        let rel = Path::new(rel_text);
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            anyhow::bail!("refusing a path that leaves its directory");
        }
        let root =
            std::fs::canonicalize(root).with_context(|| format!("resolving {}", root.display()))?;
        let mut at = root.clone();
        let mut parts = rel.components().peekable();
        while let Some(part) = parts.next() {
            let Component::Normal(seg) = part else {
                anyhow::bail!("refusing a path that leaves its directory");
            };
            at = at.join(seg);
            let last = parts.peek().is_none();
            if let Ok(real) = std::fs::canonicalize(&at) {
                if !real.starts_with(&root) {
                    anyhow::bail!("refusing a path that leaves its directory");
                }
                if !last {
                    at = real;
                }
            }
        }
        let file_path = std::fs::canonicalize(&at).unwrap_or_else(|_| at.clone());
        if !file_path.starts_with(&root) {
            anyhow::bail!("refusing a path that leaves its directory");
        }
        Ok(at)
    }

    pub(super) fn confined_write_path(path: &Path) -> anyhow::Result<PathBuf> {
        let path_text = path
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("path is not valid utf-8"))?;
        if path_text.contains("..") {
            anyhow::bail!("refusing a path that leaves its directory");
        }
        let path = PathBuf::from(path_text);
        let mut rel = PathBuf::new();
        let mut absolute = false;
        for c in path.components() {
            match c {
                Component::Prefix(_) | Component::RootDir => absolute = true,
                Component::Normal(n) => rel.push(n),
                Component::CurDir | Component::ParentDir => {
                    anyhow::bail!("refusing a path that leaves its directory");
                }
            }
        }
        let root = if absolute {
            Path::new("/")
        } else {
            Path::new(".")
        };
        Self::join_under(root, &rel)
    }
}
